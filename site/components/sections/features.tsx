import { Keyboard, Lock, MessageSquareText, Mic, Monitor, NotebookPen } from "lucide-react";
import { Answer, Line } from "../app-window";
import { Heading } from "../heading";
import { Item, Reveal } from "../reveal";

const features = [
  {
    icon: Mic,
    title: "Listens to both sides",
    text: "Writes a live transcript from your microphone and the other person's audio.",
    wide: true,
    visual: (
      <div className="space-y-3">
        <Line who="Them">How long would the migration take?</Line>
        <Line who="You">About two weeks, if we start on Monday.</Line>
      </div>
    ),
  },
  {
    icon: MessageSquareText,
    title: "Answers beside the line",
    text: "Answers questions and suggests what to say next, next to what prompted it.",
    visual: <Answer>Mention the rollback plan before they ask about risk.</Answer>,
  },
  {
    icon: Monitor,
    title: "Reads your screen",
    text: "Sends a picture of your screen to the vision model and answers about it.",
    visual: (
      <div className="space-y-2 rounded-lg border border-dashed border-warm/60 p-3">
        <div className="h-2 w-2/3 rounded bg-hover" />
        <div className="h-2 w-full rounded bg-raise" />
        <div className="h-2 w-4/5 rounded bg-raise" />
      </div>
    ),
  },
  {
    icon: NotebookPen,
    title: "Keeps plain notes",
    text: "Each session is a Markdown file, with a summary added when you stop.",
    wide: true,
    visual: <pre className="font-mono text-[13px] leading-6 text-soft">{"## Summary\n- Ship on Friday\n- Sam owns the demo"}</pre>,
  },
  {
    icon: Lock,
    title: "Stays on your computer",
    text: "By default it only connects to your own machine.",
    visual: (
      <p className="font-mono text-[13px] leading-6 text-soft">
        answers → 127.0.0.1:8091
        <br />
        speech → 127.0.0.1:8092
      </p>
    ),
  },
  {
    icon: Keyboard,
    title: "Shortcuts from any app",
    text: "Ctrl+Alt on Windows, Cmd+Option on a Mac, then one key.",
    wide: true,
    visual: (
      <ul className="flex flex-wrap gap-2 text-sm">
        {[["L", "Listen"], ["S", "Read screen"], ["A", "Answer now"], ["H", "Hide or show"], ["Space", "Hold to talk"]].map(([key, action]) => (
          <li key={key} className="flex items-center gap-2 rounded-lg border border-line bg-raise px-3 py-1.5">
            <kbd className="min-w-6 rounded bg-deep px-1.5 text-center font-sans text-xs">{key}</kbd>
            {action}
          </li>
        ))}
      </ul>
    ),
  },
];

export function Features() {
  return (
    <section id="features" className="wrap section">
      <Heading eyebrow="Features" title="Help while the conversation is still going" />
      <Reveal as="ul" className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        {features.map(({ icon: Icon, title, text, visual, wide }) => (
          <Item as="li" key={title} className={wide ? "lg:col-span-2" : ""}>
            <article className="card flex h-full flex-col p-6">
              <Icon className="mb-4 size-6 text-warm" aria-hidden />
              <h3>{title}</h3>
              <p className="mb-6 mt-2 text-soft">{text}</p>
              <div aria-hidden className="mt-auto rounded-xl bg-ground p-4 text-sm leading-normal">
                {visual}
              </div>
            </article>
          </Item>
        ))}
      </Reveal>
    </section>
  );
}
