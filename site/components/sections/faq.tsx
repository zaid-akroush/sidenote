import { Plus } from "lucide-react";
import { MODELS, SETUP } from "@/lib/links";
import { Heading } from "../heading";
import { Item, Reveal } from "../reveal";

const link = "underline underline-offset-4";

const questions: [string, React.ReactNode][] = [
  ["Does anything leave my computer?", "By default Sidenote only connects to your own machine. You can turn that block off and use a hosted API; then what you send goes to that provider."],
  ["What computer do I need?", <>Windows, or macOS 14.6 or later on Apple silicon. An 8 GB Mac runs a small model with short, sometimes shallow answers. 16 GB allows better ones. See the <a key="m" href={MODELS} className={link}>model guide</a>.</>],
  ["How do I install it?", <>For now you build it from source with Rust (and Xcode on a Mac), then download the model and speech servers and a model. The <a key="s" href={SETUP} className={link}>setup guide</a> lists each step.</>],
  ["Will others see the window when I share my screen?", "There is a setting that keeps it out of shares and recordings. It is complete on Windows 10 2004 or later. Recent macOS versions let some apps capture it anyway, so test it in your meeting app first. It cannot hide from a camera pointed at your screen."],
  ["Am I allowed to record a conversation?", "That depends on where you live. Recording may need everyone's consent, so check, and ask."],
  ["Which languages does it understand?", "Set your language code, such as en or ar, in Settings. Auto-detect can guess wrong on short or quiet audio."],
  ["Where are my notes?", "In plain Markdown files on your computer. The Notes view can open the folder, edit a note, rewrite it or delete it."],
];

export function Faq() {
  return (
    <section id="faq" className="wrap section">
      <Heading eyebrow="FAQ" title="Questions" />
      <Reveal className="mx-auto max-w-2xl">
        <Item>
          {/* A shared name makes the browser keep only one open. */}
          {questions.map(([question, answer]) => (
            <details key={question} name="faq" className="group border-b border-line">
              <summary className="flex cursor-pointer list-none items-center justify-between gap-4 py-5 font-semibold [&::-webkit-details-marker]:hidden">
                {question}
                <Plus className="size-5 shrink-0 text-warm transition-transform group-open:rotate-45 motion-reduce:transition-none" aria-hidden />
              </summary>
              <p className="pb-5 text-soft">{answer}</p>
            </details>
          ))}
        </Item>
      </Reveal>
    </section>
  );
}
