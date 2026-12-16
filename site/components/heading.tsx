import { Item, Reveal } from "./reveal";

export function Heading({ eyebrow, title, children }: { eyebrow: string; title: string; children?: React.ReactNode }) {
  return (
    <Reveal className="mx-auto mb-12 max-w-2xl text-center md:mb-16">
      <Item>
        <p className="eyebrow">{eyebrow}</p>
        <h2>{title}</h2>
        {children && <p className="mt-4 text-soft">{children}</p>}
      </Item>
    </Reveal>
  );
}
