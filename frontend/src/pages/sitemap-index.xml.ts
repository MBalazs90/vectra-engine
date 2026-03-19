import type { APIContext } from "astro";
import { getAllSitemapEntries, sitemapPageCount } from "../lib/sitemap";

export async function GET(context: APIContext) {
  const site = (context.site ?? "http://localhost:4321").toString().replace(/\/$/, "");

  const entries = await getAllSitemapEntries(site);
  const pages = sitemapPageCount(entries.length);

  const sitemaps = Array.from({ length: pages }, (_, i) =>
    `  <sitemap>\n    <loc>${site}/sitemaps/${i}.xml</loc>\n  </sitemap>`
  ).join("\n");

  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${sitemaps}
</sitemapindex>`;

  return new Response(xml, {
    headers: { "Content-Type": "application/xml" },
  });
}
