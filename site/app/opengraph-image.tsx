import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { ImageResponse } from "next/og";

export const alt = "Sidenote, a private meeting assistant that runs on your own computer";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default async function Image() {
  const logo = await readFile(join(process.cwd(), "public/logo.svg"), "base64");
  return new ImageResponse(
    (
      <div style={{ width: "100%", height: "100%", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", background: "#1a1d1c", color: "#c3c9c5", fontSize: 36 }}>
        <img alt="" src={`data:image/svg+xml;base64,${logo}`} width={704} height={156} />
        <div style={{ marginTop: 48 }}>A private meeting assistant that runs on your own computer.</div>
      </div>
    ),
    size,
  );
}
