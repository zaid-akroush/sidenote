//! Client for any OpenAI-compatible server, local or hosted.
use crate::Settings;
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::time::Duration;

fn is_local(url: &reqwest::Url) -> bool {
    let host = url.host_str().unwrap_or_default().trim_matches(['[', ']']);
    host == "localhost" || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Every network call goes through here, so this is where `local_only` is enforced.
fn request(s: &Settings, method: reqwest::Method, url: &str, key: &str) -> Result<reqwest::RequestBuilder, String> {
    let url = reqwest::Url::parse(url).map_err(|e| format!("Invalid server address in Settings: {e}"))?;
    let mut client = reqwest::Client::builder();
    if s.local_only {
        if !is_local(&url) {
            return Err(format!("Blocked a connection to {}. Settings only allows servers on this computer.", url.host_str().unwrap_or("?")));
        }
        client = client.no_proxy().redirect(reqwest::redirect::Policy::none());
    }
    let r = client.build().map_err(|e| e.to_string())?.request(method, url);
    Ok(if key.is_empty() { r } else { r.bearer_auth(key) })
}

async fn checked(r: reqwest::RequestBuilder, what: &str) -> Result<reqwest::Response, String> {
    let res = r.send().await.map_err(|e| {
        if e.is_connect() { format!("{what} is not running at the address in Settings.") } else { format!("{what}: {e}") }
    })?;
    if res.status().is_success() {
        return Ok(res);
    }
    let code = res.status();
    let body: String = res.text().await.unwrap_or_default().chars().take(300).collect();
    Err(format!("{what} answered {code}: {body}"))
}

fn base(s: &Settings) -> &str {
    s.chat_url.trim_end_matches('/')
}

pub async fn models(s: &Settings) -> Result<Vec<String>, String> {
    let r = request(s, reqwest::Method::GET, &format!("{}/models", base(s)), &s.chat_key)?.timeout(Duration::from_secs(8));
    let v: Value = checked(r, "The model server").await?.json().await.map_err(|e| e.to_string())?;
    let list = v["data"].as_array().ok_or("The model server sent no model list")?;
    Ok(list.iter().filter_map(|m| m["id"].as_str().map(String::from)).collect())
}

/// Takes complete `data:` lines out of `buf` and returns their text. `None` marks the end.
pub fn drain_sse(buf: &mut Vec<u8>) -> Vec<Option<String>> {
    let mut out = vec![];
    while let Some(i) = buf.iter().position(|b| *b == b'\n') {
        let line: Vec<u8> = buf.drain(..=i).collect();
        let line = String::from_utf8_lossy(&line);
        let Some(data) = line.trim().strip_prefix("data:") else { continue };
        if data.trim() == "[DONE]" {
            out.push(None);
        } else if let Ok(v) = serde_json::from_str::<Value>(data) {
            if let Some(t) = v["choices"][0]["delta"]["content"].as_str().filter(|t| !t.is_empty()) {
                out.push(Some(t.into()));
            }
        }
    }
    out
}

/// Streams a reply. `on_text` returns false to cancel.
pub async fn chat(s: &Settings, model: &str, messages: Value, think: bool, mut on_text: impl FnMut(String) -> bool) -> Result<(), String> {
    let mut body = json!({ "model": model, "messages": messages, "stream": true });
    // llama.cpp, vLLM and similar read this; hosted APIs reject unknown fields.
    if base(s).starts_with("http://") {
        body["chat_template_kwargs"] = json!({ "enable_thinking": think });
        // Small local models wander: take the likeliest words (thinking needs some variety) and cap runaway answers.
        // No repeat penalty: it also penalises names from earlier turns, so follow-ups ("its population?") drift to another country.
        body["temperature"] = json!(if think { 0.6 } else { 0.0 });
        body["max_tokens"] = json!(if think { 4096 } else { 1024 });
    }
    let r = request(s, reqwest::Method::POST, &format!("{}/chat/completions", base(s)), &s.chat_key)?.json(&body);
    let mut stream = checked(r, "The model server").await?.bytes_stream();
    let mut buf = vec![];
    while let Some(chunk) = stream.next().await {
        buf.extend_from_slice(&chunk.map_err(|e| e.to_string())?);
        for t in drain_sse(&mut buf) {
            let Some(t) = t else { return Ok(()) };
            if !on_text(t) {
                return Ok(());
            }
        }
        if !on_text(String::new()) {
            return Ok(());
        }
    }
    Ok(())
}

pub async fn transcribe(s: &Settings, wav: Vec<u8>) -> Result<String, String> {
    let part = reqwest::multipart::Part::bytes(wav).file_name("speech.wav").mime_str("audio/wav").map_err(|e| e.to_string())?;
    // English only for now: a fixed language also stops Whisper turning noise into other scripts.
    let form = reqwest::multipart::Form::new()
        .part("file", part)
        .text("response_format", "json")
        .text("model", s.speech_model.clone())
        .text("language", "en");
    let r = request(s, reqwest::Method::POST, &s.speech_url, &s.speech_key)?.multipart(form).timeout(Duration::from_secs(60));
    let v: Value = checked(r, "The speech server").await?.json().await.map_err(|e| e.to_string())?;
    let text = v["text"].as_str().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(if is_noise(&text) { String::new() } else { text })
}

/// Whisper labels non-speech as [MUSIC] or (applause), and turns hiss into digits or stray symbols.
fn is_noise(t: &str) -> bool {
    (t.starts_with('[') && t.ends_with(']')) || (t.starts_with('(') && t.ends_with(')')) || !t.chars().any(char::is_alphabetic)
}

#[cfg(test)]
mod tests {
    #[test]
    fn local_only_blocks_other_hosts() {
        let mut s = crate::Settings::default();
        let mut ok = |url: &str, local| {
            s.local_only = local;
            super::request(&s, reqwest::Method::GET, url, "").is_ok()
        };
        for url in ["http://127.0.0.1:8091/v1", "http://localhost:1", "http://[::1]:1"] {
            assert!(ok(url, true), "{url}");
        }
        for url in ["https://example.com", "http://127.0.0.1.example.com", "http://localhost@example.com", "http://192.168.1.5"] {
            assert!(!ok(url, true), "{url}");
            assert!(ok(url, false), "{url}");
        }
    }

    #[test]
    fn drops_noise_keeps_speech() {
        for t in ["[MUSIC]", "(applause)", "00000000", "...", ""] {
            assert!(super::is_noise(t), "{t}");
        }
        assert!(!super::is_noise("Can we ship by Friday?"));
    }

    #[test]
    fn sse_survives_split_chunks() {
        let mut buf = b"data: {\"choices\":[{\"delta\":{\"content\":\"h\xc3".to_vec();
        assert!(super::drain_sse(&mut buf).is_empty());
        buf.extend(b"\xa9\"}}]}\n\ndata: [DONE]\n");
        assert_eq!(super::drain_sse(&mut buf), vec![Some("hé".to_string()), None]);
    }
}
