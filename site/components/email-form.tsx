"use client";

import { useId, useState } from "react";
import { parseEmail } from "@/lib/waitlist";

export function EmailForm({ className = "" }: { className?: string }) {
  const id = useId();
  const [state, setState] = useState<"idle" | "loading" | "done">("idle");
  const [error, setError] = useState("");

  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const email = parseEmail(new FormData(event.currentTarget).get("email"));
    if (!email) return setError("Enter a valid email address.");
    setError("");
    setState("loading");
    const response = await fetch("/api/waitlist", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ email }),
    }).catch(() => null);
    if (response?.ok) return setState("done");
    setState("idle");
    setError("That did not go through. Please try again.");
  }

  return (
    <div className={`w-full max-w-md ${className}`}>
      <label htmlFor={id} className="mb-2 block text-sm text-muted">
        Get news of new releases by email
      </label>
      <form onSubmit={submit} noValidate className="flex flex-col gap-2 sm:flex-row">
        <input
          id={id}
          name="email"
          type="email"
          autoComplete="email"
          placeholder="you@example.com"
          disabled={state === "done"}
          aria-invalid={!!error}
          aria-describedby={`${id}-note`}
          className="min-h-11 w-full min-w-0 rounded-[10px] border border-line bg-deep px-4 text-base placeholder:text-muted sm:flex-1"
        />
        <button type="submit" className="btn btn-secondary" disabled={state !== "idle"}>
          {state === "loading" ? "Sending…" : state === "done" ? "Sent" : "Notify me"}
        </button>
      </form>
      <p id={`${id}-note`} role="status" className={`mt-2 min-h-6 text-sm ${error ? "text-bad" : "text-warm"}`}>
        {error || (state === "done" && "Thanks, we have your address.")}
      </p>
    </div>
  );
}
