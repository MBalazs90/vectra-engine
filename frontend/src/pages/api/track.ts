import type { APIContext } from "astro";

const BACKEND_URL = process.env.PUBLIC_BACKEND_URL || "http://localhost:3000";

/** Proxy /api/track to the backend for cookieless analytics. */
export async function POST(context: APIContext) {
  const body = await context.request.text();

  const headers: Record<string, string> = {
    "Content-Type": "application/json",
  };

  // Forward visitor IP for hashing
  const forwarded = context.request.headers.get("x-forwarded-for");
  if (forwarded) {
    headers["x-forwarded-for"] = forwarded;
  }
  const userAgent = context.request.headers.get("user-agent");
  if (userAgent) {
    headers["user-agent"] = userAgent;
  }

  const res = await fetch(`${BACKEND_URL}/api/track`, {
    method: "POST",
    headers,
    body,
  });

  return new Response(await res.text(), {
    status: res.status,
    headers: { "Content-Type": res.headers.get("Content-Type") || "application/json" },
  });
}
