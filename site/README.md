# Sidenote website

Next.js (App Router), TypeScript, Tailwind CSS, Framer Motion, Lucide.

```sh
npm install
npm run dev     # http://localhost:3000
npm test        # email validation (Node 23.6+ for TypeScript in node --test)
npm run lint
npm run build && npm start
```

Deploy on Vercel: import the repository and set **Root Directory** to `site`. No environment variables are needed.

The waitlist form only writes addresses to the server log (`app/api/waitlist/route.ts`). Connect a database or an email service before relying on it.

Copy and facts come from the root `README.md` and `docs/`; update both together. Links point at the GitHub repository (`lib/links.ts`), which has to be public for visitors to open them.
