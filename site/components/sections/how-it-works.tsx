import { SETUP } from "@/lib/links";
import { Heading } from "../heading";
import { Item, Reveal } from "../reveal";

const steps = [
  ["Start the launcher", "After the one-time setup, open Sidenote.cmd on Windows or Sidenote.command on a Mac. It starts the model and speech servers, then the app."],
  ["Press Listen", "Wear headphones so your voice and theirs stay separate. Choose whether Sidenote only takes notes or also answers."],
  ["Press Listen again", "The transcript is saved first, then a short summary is added on top."],
];

export function HowItWorks() {
  return (
    <section id="how-it-works" className="border-y border-line bg-deep">
      <div className="wrap section">
        <Heading eyebrow="How it works" title="Three steps, then pay attention to the room">
          The first run needs a build and a model download. The <a href={SETUP} className="underline underline-offset-4">setup guide</a> walks through both.
        </Heading>
        <Reveal as="ol" className="grid gap-8 md:grid-cols-3">
          {steps.map(([title, text], i) => (
            <Item as="li" key={title} className="border-t border-line pt-6">
              <span className="mb-4 grid size-10 place-items-center rounded-full bg-warm font-semibold text-warm-ink">{i + 1}</span>
              <h3>{title}</h3>
              <p className="mt-2 text-soft">{text}</p>
            </Item>
          ))}
        </Reveal>
      </div>
    </section>
  );
}
