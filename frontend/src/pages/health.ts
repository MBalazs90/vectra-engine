import type { APIContext } from "astro";

export function GET(context: APIContext) {
  return new Response("ok", {
    status: 200,
    headers: { "Content-Type": "text/plain" },
  });
}
