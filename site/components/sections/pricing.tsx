import { Check } from "lucide-react";
import { SETUP } from "@/lib/links";
import { Heading } from "../heading";
import { Item, Reveal } from "../reveal";

const included = [
  "Live transcript, answers and screen reading",
  "Notes and summaries as Markdown files",
  "Global keyboard shortcuts",
  "Models that run on your own computer",
  "Windows and Apple silicon Macs",
  "No account",
];

export function Pricing() {
  return (
    <section id="pricing" className="border-y border-line bg-deep">
      <div className="wrap section">
        <Heading eyebrow="Pricing" title="Free">
          The models run on your hardware, so there is no subscription.
        </Heading>
        <Reveal>
          <Item>
            <div className="card mx-auto max-w-md bg-ground! p-8">
              <p className="text-[56px] font-semibold leading-none">
                $0
              </p>
              <ul className="my-8 space-y-3">
                {included.map((item) => (
                  <li key={item} className="flex gap-3">
                    <Check className="mt-1 size-5 shrink-0 text-warm" aria-hidden />
                    {item}
                  </li>
                ))}
              </ul>
              <a href={SETUP} className="btn btn-primary w-full">
                Download
              </a>
              <p className="mt-4 text-center text-sm text-muted">If you point it at a hosted API instead, that provider may charge you.</p>
            </div>
          </Item>
        </Reveal>
      </div>
    </section>
  );
}
