import { defineMiddleware } from "astro:middleware";

export const onRequest = defineMiddleware(async (context, next) => {
  const { pathname } = context.url;
  const secret = import.meta.env.ADMIN_SECRET || "";

  // ── Secret admin gate ──
  if (secret) {
    const gatePrefix = `/gate-${secret}`;

    if (pathname.startsWith(gatePrefix + "/admin") || pathname.startsWith(gatePrefix + "/auth")) {
      const realPath = pathname.slice(gatePrefix.length);
      return context.rewrite(realPath);
    }

    if (pathname.startsWith("/admin") || pathname.startsWith("/auth")) {
      return new Response("Not Found", { status: 404 });
    }
  }

  const response = await next();

  // ── Edge caching for public pages ──
  // Admin/auth pages are never cached. Public pages cached for 60s with 5min stale-while-revalidate.
  if (!pathname.startsWith("/admin") && !pathname.startsWith("/auth") && !pathname.startsWith("/api") && !pathname.startsWith("/gate-")) {
    response.headers.set("CDN-Cache-Control", "public, s-maxage=60, stale-while-revalidate=300");
  }

  return response;
});
