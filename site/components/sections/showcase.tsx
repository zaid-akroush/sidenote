"use client";

import { MotionConfig, motion } from "framer-motion";
import { useState } from "react";
import { AppWindow, type View } from "../app-window";
import { Heading } from "../heading";

const views: View[] = ["Live", "Notes", "Settings"];

export function Showcase() {
  const [view, setView] = useState<View>("Live");
  return (
    <section className="wrap section">
      <Heading eyebrow="The window" title="One small window, three views">
        It sits on top of your other windows, and you can see through it if you like.
      </Heading>
      {/* Native radios give arrow-key switching without extra script. */}
      <fieldset className="mx-auto mb-8 flex w-fit gap-1 rounded-xl border border-line bg-deep p-1">
        <legend className="sr-only">Choose a view</legend>
        {views.map((name) => (
          <label key={name} className="cursor-pointer">
            <input type="radio" name="view" value={name} checked={view === name} onChange={() => setView(name)} className="peer sr-only" />
            <span className="block rounded-lg px-4 py-2 text-base font-medium text-soft peer-checked:bg-raise peer-checked:text-text peer-focus-visible:outline-2 peer-focus-visible:outline-warm">
              {name}
            </span>
          </label>
        ))}
      </fieldset>
      {/* Fixed height so switching views does not move the page. */}
      <div className="mx-auto h-[540px] max-w-4xl md:h-[400px]">
        <MotionConfig reducedMotion="user">
          <motion.div key={view} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.25, ease: "easeOut" }}>
            <AppWindow view={view} />
          </motion.div>
        </MotionConfig>
      </div>
    </section>
  );
}
