"use client";

import { MotionConfig, motion } from "framer-motion";

type Props = { children: React.ReactNode; className?: string; as?: "div" | "ul" | "ol" | "li" };

// Fades its <Item> children up, one after another, the first time it scrolls into view.
export function Reveal({ children, className, as = "div" }: Props) {
  const Tag = motion[as];
  return (
    <MotionConfig reducedMotion="user">
      <Tag className={className} initial="hidden" whileInView="show" viewport={{ once: true, margin: "-60px" }} transition={{ staggerChildren: 0.08 }}>
        {children}
      </Tag>
    </MotionConfig>
  );
}

export function Item({ children, className, as = "div" }: Props) {
  const Tag = motion[as];
  return (
    <Tag
      data-reveal
      className={className}
      variants={{ hidden: { opacity: 0, y: 20 }, show: { opacity: 1, y: 0, transition: { duration: 0.5, ease: "easeOut" } } }}
    >
      {children}
    </Tag>
  );
}
