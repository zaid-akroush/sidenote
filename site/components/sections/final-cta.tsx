import { Download } from "lucide-react";
import { SETUP } from "@/lib/links";
import { EmailForm } from "../email-form";
import { Item, Reveal } from "../reveal";

export function FinalCta() {
  return (
    <section className="wrap section">
      <Reveal>
        <Item className="flex flex-col items-center rounded-2xl border border-line bg-gradient-to-b from-raise to-warm/15 px-6 py-16 text-center">
          <h2 className="max-w-2xl">Keep your eyes on the person, not your notes.</h2>
          <a href={SETUP} className="btn btn-primary mt-8">
            <Download className="size-4" aria-hidden />
            Download
          </a>
          <EmailForm className="mt-8" />
        </Item>
      </Reveal>
    </section>
  );
}
