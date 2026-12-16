"use client";

import { AnimatePresence, MotionConfig, motion } from "framer-motion";
import { Menu, X } from "lucide-react";
import Image from "next/image";
import { useEffect, useRef, useState } from "react";
import { NAV, SETUP } from "@/lib/links";

export function Navbar() {
  const [scrolled, setScrolled] = useState(false);
  const [open, setOpen] = useState(false);
  const toggle = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 8);
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, []);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      setOpen(false);
      toggle.current?.focus();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open]);

  return (
    <header className={`sticky top-0 z-40 border-b transition-colors ${scrolled || open ? "border-line bg-ground/80 backdrop-blur-md" : "border-transparent"}`}>
      <nav aria-label="Main" className="wrap flex h-16 items-center gap-8">
        <a href="#main" className="shrink-0">
          <Image src="/logo.svg" alt="Sidenote home" width={126} height={28} priority />
        </a>
        <ul className="hidden gap-6 text-base md:flex">
          {NAV.map((link) => (
            <li key={link.href}>
              <a href={link.href} className="text-soft hover:text-text">
                {link.label}
              </a>
            </li>
          ))}
        </ul>
        <a href={SETUP} className="btn btn-primary ml-auto hidden md:inline-flex">
          Download
        </a>
        <button
          ref={toggle}
          type="button"
          className="ml-auto grid size-11 place-items-center md:hidden"
          aria-expanded={open}
          aria-controls="mobile-menu"
          aria-label={open ? "Close menu" : "Open menu"}
          onClick={() => setOpen(!open)}
        >
          {open ? <X /> : <Menu />}
        </button>
      </nav>
      <MotionConfig reducedMotion="user">
        <AnimatePresence>
          {open && (
            <motion.div
              id="mobile-menu"
              className="absolute inset-x-0 top-full border-b border-line bg-deep md:hidden"
              initial={{ opacity: 0, y: -8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.2 }}
            >
              <ul className="wrap flex flex-col py-3">
                {NAV.map((link) => (
                  <li key={link.href}>
                    <a href={link.href} className="block py-3" onClick={() => setOpen(false)}>
                      {link.label}
                    </a>
                  </li>
                ))}
                <li className="pt-2">
                  <a href={SETUP} className="btn btn-primary w-full" onClick={() => setOpen(false)}>
                    Download
                  </a>
                </li>
              </ul>
            </motion.div>
          )}
        </AnimatePresence>
      </MotionConfig>
    </header>
  );
}
