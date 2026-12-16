// HTML mock of the app window, following ui/index.html and ui/style.css.
import { ArrowUp, Mic, Monitor, X, Zap } from "lucide-react";

export type View = "Live" | "Notes" | "Settings";

export function Mark({ className = "size-6" }: { className?: string }) {
  return (
    // eslint-disable-next-line @next/next/no-img-element -- tiny static SVG
    <img src="/mark.svg" alt="" width={24} height={24} className={className} />
  );
}

export function Line({ who, children }: { who: string; children: React.ReactNode }) {
  return (
    <p className={who === "You" ? "text-soft" : "text-text"}>
      <b className="block text-xs font-semibold text-muted">{who}</b>
      {children}
    </p>
  );
}

export function Answer({ children }: { children: React.ReactNode }) {
  return <p className="rounded-lg bg-raise px-3 py-2 text-[15px] shadow-[inset_2px_0_0_var(--warm)]">{children}</p>;
}

function Live() {
  const rows: [string, string, string?][] = [
    ["Them", "Can we move the launch to the first week of March?", "Yes, if testing starts by mid February. Ask who can cover the Windows build."],
    ["You", "Let me check what is left on our side."],
    ["Them", "What does the beta still need?", "An installer and a short setup guide are the two open items you mentioned."],
  ];
  return (
    <>
      <div className="space-y-4 p-4">
        {rows.map(([who, said, answer]) => (
          <div key={said} className="grid gap-x-6 gap-y-2 @xl:grid-cols-[2fr_3fr]">
            <Line who={who}>{said}</Line>
            {answer && <Answer>{answer}</Answer>}
          </div>
        ))}
      </div>
      <div className="space-y-2 border-t border-line bg-deep p-3">
        <div className="relative rounded-full border border-line bg-ground py-2 pl-4 pr-12 text-muted">
          Ask anything
          <span className="absolute right-1 top-1 grid size-8 place-items-center rounded-full bg-text text-deep">
            <ArrowUp className="size-4" />
          </span>
        </div>
        <div className="flex flex-wrap items-center gap-2 text-[13px] font-medium">
          {[
            [Monitor, "Read screen"],
            [Zap, "Answer now"],
          ].map(([Icon, label]) => (
            <span key={label as string} className="flex h-8 items-center gap-2 rounded-full border border-warm/30 bg-warm/10 px-3 text-warm">
              <Icon className="size-4" />
              {label as string}
            </span>
          ))}
          <Mic className="mx-2 size-4 text-soft" />
          <span className="ml-auto flex gap-1 rounded-lg border border-line bg-ground p-0.5">
            <span className="rounded-md bg-raise px-3 py-0.5">Fast</span>
            <span className="px-3 py-0.5 text-soft">Deep</span>
          </span>
        </div>
      </div>
    </>
  );
}

function Notes() {
  return (
    <div className="grid @xl:grid-cols-[220px_1fr]">
      <ul className="hidden space-y-1 border-r border-line bg-deep p-3 @xl:block">
        {["Launch planning", "Design review", "Weekly check-in"].map((name, i) => (
          <li key={name} className={`rounded-lg px-2 py-1.5 font-medium ${i === 0 ? "bg-raise" : ""}`}>
            {name}
            <small className="block font-normal text-muted">{["Today", "Monday", "Last week"][i]}</small>
          </li>
        ))}
      </ul>
      <div className="p-4">
        <pre className="whitespace-pre-wrap font-mono text-[13px] leading-6 text-soft">{`# Launch planning

## Summary
- Launch may move to the first week of March
- Testing has to start by mid February
- Open: installer, setup guide

## Transcript
Them: Can we move the launch to the first week of March?
You: Let me check what is left on our side.`}</pre>
        <p className="mt-4 rounded-lg border border-line bg-deep px-3 py-2 text-muted">Change this note, e.g. list only the action items</p>
      </div>
    </div>
  );
}

function Settings() {
  const fields = [
    ["Model server address", "http://127.0.0.1:8091"],
    ["Transcription address", "http://127.0.0.1:8092"],
    ["While listening", "Answer questions I am asked"],
  ];
  return (
    <div className="mx-auto max-w-lg space-y-3 p-4">
      {fields.map(([label, value]) => (
        <div key={label}>
          <p className="mb-1 font-medium">{label}</p>
          <p className="rounded-lg border border-line bg-deep px-3 py-1.5 text-soft">{value}</p>
        </div>
      ))}
      {["Keep this window out of screen shares and recordings", "Block connections to anything but this computer"].map((label) => (
        <p key={label} className="flex items-start gap-2">
          <span className="mt-1 grid size-4 shrink-0 place-items-center rounded bg-warm text-[11px] font-bold text-warm-ink">✓</span>
          {label}
        </p>
      ))}
    </div>
  );
}

const views = { Live, Notes, Settings };
const labels = {
  Live: "Sidenote's Live view: a transcript with suggested answers beside the lines they belong to.",
  Notes: "Sidenote's Notes view: saved sessions and a Markdown note with a summary and transcript.",
  Settings: "Sidenote's Settings view: local server addresses and privacy options.",
};

export function AppWindow({ view = "Live" }: { view?: View }) {
  const Body = views[view];
  return (
    <div role="img" aria-label={labels[view]} className="@container overflow-hidden rounded-xl border border-line bg-ground text-left text-sm leading-normal shadow-2xl shadow-black/40">
      <div className="flex h-12 items-center gap-1 border-b border-line bg-deep px-3">
        <Mark className="mr-2 size-6" />
        {(Object.keys(views) as View[]).map((name) => (
          <span key={name} className={`rounded-lg px-2 py-1 font-medium ${name === view ? "bg-raise" : "text-soft"}`}>
            {name}
          </span>
        ))}
        <span className="ml-3 hidden items-center gap-2 text-[13px] text-muted @xl:flex">
          <span className="size-1.5 rounded-full bg-warm" />
          Listening
        </span>
        <span className="ml-auto hidden rounded-lg bg-warm px-3 py-1 font-semibold text-warm-ink @md:block">Listen</span>
        <X className="ml-auto size-4 text-soft @md:ml-2" />
      </div>
      <Body />
    </div>
  );
}
