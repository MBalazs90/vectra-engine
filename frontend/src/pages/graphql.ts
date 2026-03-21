import type { APIContext } from "astro";

const BACKEND_URL = process.env.PUBLIC_BACKEND_URL || "http://localhost:3000";

/**
 * Proxy /graphql requests from the browser to the backend.
 * In production (ECS), both containers share localhost but on different ports.
 * The browser can only reach port 80 (frontend), so we forward to port 3000.
 */
export async function POST(context: APIContext) {
  const body = await context.request.text();

  const headers: Record<string, string> = {
    "Content-Type": "application/json",
  };

  // Forward cookie header for session auth
  const cookie = context.request.headers.get("cookie");
  if (cookie) {
    headers["cookie"] = cookie;
  }

  const res = await fetch(`${BACKEND_URL}/graphql`, {
    method: "POST",
    headers,
    body,
  });

  const responseHeaders = new Headers();
  responseHeaders.set("Content-Type", res.headers.get("Content-Type") || "application/json");

  // Forward all set-cookie headers (login/logout sessions)
  for (const value of res.headers.getSetCookie()) {
    responseHeaders.append("set-cookie", value);
  }

  return new Response(await res.text(), {
    status: res.status,
    headers: responseHeaders,
  });
}
