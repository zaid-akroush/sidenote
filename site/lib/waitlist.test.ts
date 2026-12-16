import assert from "node:assert/strict";
import { test } from "node:test";
import { parseEmail } from "./waitlist.ts";

test("accepts and normalises a normal address", () => {
  assert.equal(parseEmail("  Ada@Example.co.uk "), "ada@example.co.uk");
});

test("rejects anything else", () => {
  for (const bad of [undefined, 7, {}, "", "a", "a@b", "a b@c.de", "a@@c.de", "a@c..de", "a@c.de\nx", `${"a".repeat(250)}@c.de`])
    assert.equal(parseEmail(bad), null, String(bad));
});
