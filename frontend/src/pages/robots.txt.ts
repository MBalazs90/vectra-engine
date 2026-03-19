import type { APIContext } from "astro";

export function GET(context: APIContext) {
  const siteUrl = context.site ?? "http://localhost:4321";
  return new Response(
    `User-agent: *
Allow: /
Disallow: /admin/
Disallow: /auth/

Sitemap: ${siteUrl}sitemap-index.xml
`,
    { headers: { "Content-Type": "text/plain" } }
  );
}
