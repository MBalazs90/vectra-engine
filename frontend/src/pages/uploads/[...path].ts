import type { APIContext } from "astro";

const BACKEND_URL = process.env.PUBLIC_BACKEND_URL || "http://localhost:3000";

/** Proxy /uploads/* to the backend and set long-lived cache headers. */
export async function GET(context: APIContext) {
  const path = context.params.path;
  const res = await fetch(`${BACKEND_URL}/uploads/${path}`);

  if (!res.ok) {
    return new Response("Not Found", { status: 404 });
  }

  return new Response(res.body, {
    status: 200,
    headers: {
      "Content-Type": res.headers.get("Content-Type") || "application/octet-stream",
      "Cache-Control": "public, max-age=31536000, immutable",
    },
  });
}
