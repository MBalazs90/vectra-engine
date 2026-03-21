import { defineMiddleware } from "astro:middleware";

export const onRequest = defineMiddleware(async (context, next) => {
  const { pathname } = context.url;
  const secret = process.env.ADMIN_SECRET || "";

  // ── Secret admin gate ──
  if (secret) {
    const gatePrefix = `/gate-${secret}`;

    // Visiting /gate-{secret} sets a cookie and redirects to /admin
    if (pathname.startsWith(gatePrefix)) {
      const realPath = pathname.slice(gatePrefix.length) || "/admin";
      return new Response(null, {
        status: 302,
        headers: {
          "Location": realPath,
          "Set-Cookie": `admin_gate=${secret}; Path=/; HttpOnly; SameSite=Lax; Max-Age=86400`,
        },
      });
    }

    // Block /admin and /auth unless gate cookie is present
    if (pathname.startsWith("/admin") || pathname.startsWith("/auth")) {
      const cookies = context.request.headers.get("cookie") || "";
      const hasGate = cookies.includes(`admin_gate=${secret}`);
      if (!hasGate) {
        return new Response("Not Found", { status: 404 });
      }
    }
  }

  const response = await next();

  // ── Edge caching for public pages ──
  if (!pathname.startsWith("/admin") && !pathname.startsWith("/auth") && !pathname.startsWith("/api") && !pathname.startsWith("/gate-") && !pathname.startsWith("/uploads") && pathname !== "/graphql") {
    // Cache-Control: browsers don't cache, but Cloudflare edge does for 60s
    response.headers.set("Cache-Control", "public, max-age=0, s-maxage=60, stale-while-revalidate=300");
  }

  return response;
});
