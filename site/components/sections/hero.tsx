import { Download } from "lucide-react";
import { SETUP } from "@/lib/links";
import { AppWindow } from "../app-window";
import { EmailForm } from "../email-form";
import { Item, Reveal } from "../reveal";

const headline = "Your meeting, with notes in the margin.";

export function Hero() {
  return (
    <section className="wrap overflow-x-clip pb-[72px] pt-12 text-center md:pb-[120px] md:pt-24">
      <p className="mx-auto mb-6 w-fit rounded-full border border-line bg-deep px-4 py-1 text-sm text-soft">Runs on Windows and Apple silicon Macs</p>
      <h1 className="mx-auto max-w-4xl">
        {headline.split(" ").map((word, i) => (
          <span key={i}>
            <span className={`word ${i > 3 ? "text-warm" : ""}`} style={{ animationDelay: `${i * 70}ms` }}>
              {word}
            </span>{" "}
          </span>
        ))}
      </h1>
      <p className="mx-auto mt-6 max-w-xl text-soft">
        Sidenote listens to a conversation, answers questions, reads your screen and keeps notes, using models that run on your own computer.
      </p>
      <div className="mt-8 flex flex-col justify-center gap-3 sm:flex-row">
        <a href={SETUP} className="btn btn-primary">
          <Download className="size-4" aria-hidden />
          Download
        </a>
        <a href="#how-it-works" className="btn btn-secondary">
          See how it works
        </a>
      </div>
      <EmailForm className="mx-auto mt-8" />
      <div className="relative mx-auto mt-12 max-w-4xl md:mt-16">
        <div aria-hidden className="glow pointer-events-none absolute -inset-x-32 -inset-y-24 -z-10" />
        <Reveal>
          <Item>
            <AppWindow />
          </Item>
        </Reveal>
      </div>
    </section>
  );
}
