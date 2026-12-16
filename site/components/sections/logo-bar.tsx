// Real dependencies and tested models (docs/MODELS.md), set as text: no third-party logos.
const names = ["llama.cpp", "whisper.cpp", "Qwen3.5", "SmolVLM2", "Ornith", "Rust", "Tauri"];

export function LogoBar() {
  return (
    <section aria-labelledby="built-with" className="border-y border-line py-8">
      <p id="built-with" className="wrap mb-5 text-center text-sm text-muted">
        Works with tools and models that run on your machine
      </p>
      <div className="overflow-hidden">
        <div className="marquee">
          {[false, true].map((copy) => (
            <ul key={String(copy)} aria-hidden={copy || undefined}>
              {names.map((name) => (
                <li key={name} className="px-6 text-xl font-semibold text-muted md:text-2xl">
                  {name}
                </li>
              ))}
            </ul>
          ))}
        </div>
      </div>
    </section>
  );
}
