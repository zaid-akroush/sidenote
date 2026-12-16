import Image from "next/image";
import { GUIDE, MODELS, NAV, REPO, SETUP } from "@/lib/links";

const columns = [
  { title: "Product", links: NAV },
  { title: "Docs", links: [{ href: SETUP, label: "Setup" }, { href: GUIDE, label: "User guide" }, { href: MODELS, label: "Models" }] },
  { title: "Project", links: [{ href: REPO, label: "GitHub" }, { href: `${REPO}/issues`, label: "Report a problem" }] },
];

export function Footer() {
  return (
    <footer className="border-t border-line bg-deep">
      <div className="wrap grid gap-10 py-16 sm:grid-cols-3 lg:grid-cols-[2fr_1fr_1fr_1fr]">
        <div className="sm:col-span-3 lg:col-span-1">
          <Image src="/logo.svg" alt="Sidenote" width={126} height={28} />
          <p className="mt-4 max-w-xs text-base text-soft">A private meeting assistant that runs on your own computer.</p>
        </div>
        {columns.map(({ title, links }) => (
          <nav key={title} aria-label={title}>
            <p className="mb-3 font-semibold">{title}</p>
            <ul className="space-y-2 text-base">
              {links.map(({ href, label }) => (
                <li key={label}>
                  <a href={href} className="text-soft hover:text-text">
                    {label}
                  </a>
                </li>
              ))}
            </ul>
          </nav>
        ))}
      </div>
      <p className="wrap border-t border-line py-6 text-sm text-muted">
        © 2026 Sidenote. Set in Hanken Grotesk; logo lettering based on Gochi Hand. Both under the SIL Open Font License.
      </p>
    </footer>
  );
}
