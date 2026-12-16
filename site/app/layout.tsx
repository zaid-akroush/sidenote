import type { Metadata, Viewport } from "next";
import localFont from "next/font/local";
import "./globals.css";

const hanken = localFont({ src: "./fonts/HankenGrotesk.ttf", weight: "100 900", variable: "--font-hanken" });

const title = "Sidenote: a private meeting assistant";
const description =
  "Sidenote listens to a conversation, answers questions, reads your screen and keeps notes, using models on your own computer. For Windows and Apple silicon Macs.";

export const metadata: Metadata = {
  metadataBase: new URL(
    process.env.VERCEL_PROJECT_PRODUCTION_URL
      ? `https://${process.env.VERCEL_PROJECT_PRODUCTION_URL}`
      : "http://localhost:3000",
  ),
  title,
  description,
  openGraph: { title, description, siteName: "Sidenote", type: "website", url: "/" },
  twitter: { card: "summary_large_image", title, description },
};

export const viewport: Viewport = { themeColor: "#1a1d1c", colorScheme: "dark" };

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" className={hanken.variable} data-scroll-behavior="smooth">
      <body>
        {/* Scroll reveals start hidden; show everything when scripts are off. */}
        <noscript>
          <style>{`[data-reveal]{opacity:1!important;transform:none!important}`}</style>
        </noscript>
        {children}
      </body>
    </html>
  );
}
