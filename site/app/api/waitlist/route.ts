import { parseEmail } from "@/lib/waitlist";

export async function POST(request: Request) {
  const body = await request.json().catch(() => null);
  const email = parseEmail(body?.email);
  if (!email) return Response.json({ error: "Enter a valid email address." }, { status: 400 });
  // shortcut: addresses only reach the server log and are not stored or rate limited; add a database or Resend before collecting real signups.
  console.log("waitlist signup:", email);
  return Response.json({ ok: true });
}
