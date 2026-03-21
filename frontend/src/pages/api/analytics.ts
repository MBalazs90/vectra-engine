import type { APIContext } from "astro";

const BACKEND_URL = process.env.PUBLIC_BACKEND_URL || "http://localhost:3000";

/** Proxy /api/analytics to the backend so browser requests can use session auth. */
export async function GET(context: APIContext) {
  const headers: Record<string, string> = {};

  const cookie = context.request.headers.get("cookie");
  if (cookie) {
    headers.cookie = cookie;
  }

  const res = await fetch(`${BACKEND_URL}/api/analytics${context.url.search}`, {
    method: "GET",
    headers,
  });

  return new Response(await res.text(), {
    status: res.status,
    headers: {
      "Content-Type": res.headers.get("Content-Type") || "application/json",
      "Cache-Control": "no-store",
    },
  });
}
