//! Client for any OpenAI-compatible server, local or hosted.
use crate::Settings;
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::sync::OnceLock;
use std::time::Duration;

fn is_local(url: &reqwest::Url) -> bool {
    let host = url.host_str().unwrap_or_default().trim_matches(['[', ']']);
    host == "localhost" || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Every network call goes through here, so this is where `local_only` is enforced.
fn request(s: &Settings, method: reqwest::Method, url: &str, key: &str) -> Result<reqwest::RequestBuilder, String> {
    let url = reqwest::Url::parse(url).map_err(|e| format!("Invalid server address in Settings: {e}"))?;
    if s.local_only && !is_local(&url) {
        return Err(format!("Blocked a connection to {}. Settings only allows servers on this computer.", url.host_str().unwrap_or("?")));
    }
    // One client per mode, built once: a new client per call redid the TLS setup and dropped
    // the open connection, for every utterance and every reply.
    static LOCAL: OnceLock<reqwest::Client> = OnceLock::new();
    static ANY: OnceLock<reqwest::Client> = OnceLock::new();
    let client = if s.local_only {
        LOCAL.get_or_init(|| reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).build().expect("HTTP client"))
    } else {
        ANY.get_or_init(reqwest::Client::new)
    };
    let r = client.request(method, url);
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

/// `reload` makes llama-server look in its models folder again.
pub async fn model_list(s: &Settings, reload: bool) -> Result<Vec<Value>, String> {
    let url = format!("{}/models{}", base(s), if reload { "?reload=1" } else { "" });
    let r = request(s, reqwest::Method::GET, &url, &s.chat_key)?.timeout(Duration::from_secs(8));
    let v: Value = checked(r, "The model server").await?.json().await.map_err(|e| e.to_string())?;
    Ok(v["data"].as_array().ok_or("The model server sent no model list")?.clone())
}

pub async fn models(s: &Settings) -> Result<Vec<String>, String> {
    Ok(model_list(s, false).await?.iter().filter_map(|m| m["id"].as_str().map(String::from)).collect())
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
        // DRY penalises repeated phrases, not single words, so tiny models stop looping and names still carry over.
        body["dry_multiplier"] = json!(0.8);
    }
    let r = request(s, reqwest::Method::POST, &format!("{}/chat/completions", base(s)), &s.chat_key)?.json(&body);
    // A hung server must not hold a reply, a summary or the end of a session forever.
    // Loading a model from disk can take a while, so the first reply gets longer than later pieces.
    let stalled = || "The model server stopped responding.".to_string();
    let mut stream = tokio::time::timeout(Duration::from_secs(180), checked(r, "The model server")).await.map_err(|_| stalled())??.bytes_stream();
    let mut buf = vec![];
    while let Some(chunk) = tokio::time::timeout(Duration::from_secs(60), stream.next()).await.map_err(|_| stalled())? {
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
/// Room noise that passes the volume gate also comes back as stock words Whisper learnt from subtitles.
// ponytail: fixed list of Whisper's usual inventions; a real "you" said alone is lost, which costs little.
fn is_noise(t: &str) -> bool {
    let bare = t.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    const INVENTED: [&str; 6] = ["you", "i", "bye", "thanks for watching", "thank you for watching", "please subscribe"];
    (t.starts_with('[') && t.ends_with(']')) || (t.starts_with('(') && t.ends_with(')')) || !t.chars().any(char::is_alphabetic)
        || INVENTED.contains(&bare.as_str())
}

const WIKI: &str = "https://en.wikipedia.org/w/api.php";

/// The opening paragraphs of the Wikipedia articles that best match a question, so a small model
/// answers current facts from a source instead of from memory. Empty when nothing matches.
pub async fn look_up(s: &Settings, question: &str) -> Result<String, String> {
    let get = |params: &[(&str, &str)]| -> Result<reqwest::RequestBuilder, String> {
        let url = reqwest::Url::parse_with_params(WIKI, params.iter().chain(&[("format", "json"), ("formatversion", "2")])).map_err(|e| e.to_string())?;
        // Wikipedia asks API clients to name themselves.
        Ok(request(s, reqwest::Method::GET, url.as_str(), "")?.header("User-Agent", "Sidenote/0.1 (desktop meeting assistant)").timeout(Duration::from_secs(5)))
    };
    let hits: Value = checked(get(&[("action", "query"), ("list", "search"), ("srsearch", question), ("srlimit", "2")])?, "Wikipedia").await?.json().await.map_err(|e| e.to_string())?;
    let titles: Vec<&str> = hits["query"]["search"].as_array().into_iter().flatten().filter_map(|h| h["title"].as_str()).collect();
    if titles.is_empty() {
        return Ok(String::new());
    }
    let pages: Value = checked(get(&[("action", "query"), ("prop", "extracts"), ("exintro", "1"), ("explaintext", "1"), ("redirects", "1"), ("titles", &titles.join("|"))])?, "Wikipedia")
        .await?.json().await.map_err(|e| e.to_string())?;
    Ok(reference(&pages))
}

/// "Title: intro" per page, each cut to 2500 characters (the answer is often late in the intro) to fit a small context window.
fn reference(pages: &Value) -> String {
    let mut out = Vec::new();
    for p in pages["query"]["pages"].as_array().into_iter().flatten() {
        let (Some(title), Some(text)) = (p["title"].as_str(), p["extract"].as_str()) else { continue };
        let text: String = text.trim().chars().take(2500).collect();
        if !text.is_empty() {
            out.push(format!("{title}: {text}"));
        }
    }
    out.join("\n\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn reference_keeps_titled_intros() {
        let pages = serde_json::json!({ "query": { "pages": [
            { "title": "President of the United States", "extract": " The president is the head of state. " },
            { "title": "Missing", "missing": true },
            { "title": "Long", "extract": "x".repeat(5000) },
        ]}});
        let r = super::reference(&pages);
        assert!(r.starts_with("President of the United States: The president is the head of state.\n\nLong: "));
        assert_eq!(r.len(), "President of the United States: The president is the head of state.\n\nLong: ".len() + 2500);
    }

    #[test]
    fn look_up_obeys_local_only() {
        let s = crate::Settings::default(); // local_only is on by default
        let r = futures_util::FutureExt::now_or_never(super::look_up(&s, "president")).expect("blocked before any network call");
        assert!(r.unwrap_err().contains("Blocked"));
    }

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
        for t in ["[MUSIC]", "(applause)", "00000000", "...", "", "you", "I", "Thanks for watching!"] {
            assert!(super::is_noise(t), "{t}");
        }
        for t in ["Can we ship by Friday?", "Thank you.", "Why?", "I agree."] {
            assert!(!super::is_noise(t), "{t}");
        }
    }

    #[test]
    fn sse_survives_split_chunks() {
        let mut buf = b"data: {\"choices\":[{\"delta\":{\"content\":\"h\xc3".to_vec();
        assert!(super::drain_sse(&mut buf).is_empty());
        buf.extend(b"\xa9\"}}]}\n\ndata: [DONE]\n");
        assert_eq!(super::drain_sse(&mut buf), vec![Some("hé".to_string()), None]);
    }
}
