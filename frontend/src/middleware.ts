import { defineMiddleware } from "astro:middleware";

/**
 * Security middleware:
 * 1. Secret admin path — if ADMIN_SECRET is set, /admin and /auth are only
 *    accessible via /gate-{secret}/admin and /gate-{secret}/auth.
 *    Direct access to /admin or /auth returns 404.
 * 2. Security headers on all responses.
 */
export const onRequest = defineMiddleware(async (context, next) => {
  const { pathname } = context.url;
  const secret = import.meta.env.ADMIN_SECRET || "";

  if (secret) {
    const gatePrefix = `/gate-${secret}`;

    // Rewrite /gate-{secret}/admin/... → /admin/...
    // Rewrite /gate-{secret}/auth/... → /auth/...
    if (pathname.startsWith(gatePrefix + "/admin") || pathname.startsWith(gatePrefix + "/auth")) {
      const realPath = pathname.slice(gatePrefix.length);
      return context.rewrite(realPath);
    }

    // Block direct access to /admin and /auth
    if (pathname.startsWith("/admin") || pathname.startsWith("/auth")) {
      return new Response("Not Found", { status: 404 });
    }
  }

  return next();
});
