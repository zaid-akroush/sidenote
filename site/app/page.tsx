import { Faq } from "@/components/sections/faq";
import { Features } from "@/components/sections/features";
import { FinalCta } from "@/components/sections/final-cta";
import { Footer } from "@/components/sections/footer";
import { Hero } from "@/components/sections/hero";
import { HowItWorks } from "@/components/sections/how-it-works";
import { LogoBar } from "@/components/sections/logo-bar";
import { Navbar } from "@/components/sections/navbar";
import { Pricing } from "@/components/sections/pricing";
import { Showcase } from "@/components/sections/showcase";

export default function Home() {
  return (
    <>
      <a href="#main" className="btn btn-primary sr-only focus:not-sr-only focus:fixed! focus:left-4 focus:top-3 focus:z-50">
        Skip to content
      </a>
      <Navbar />
      <main id="main">
        <Hero />
        <LogoBar />
        <Features />
        <HowItWorks />
        <Showcase />
        <Pricing />
        <Faq />
        <FinalCta />
      </main>
      <Footer />
    </>
  );
}
