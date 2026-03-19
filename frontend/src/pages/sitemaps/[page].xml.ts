import type { APIContext } from "astro";
import {
  getAllSitemapEntries,
  MAX_URLS_PER_SITEMAP,
  renderUrlset,
  sitemapPageCount,
} from "../../lib/sitemap";

export async function GET(context: APIContext) {
  const site = (context.site ?? "http://localhost:4321").toString().replace(/\/$/, "");
  const page = Number(context.params.page);

  if (Number.isNaN(page) || page < 0) {
    return new Response("Not found", { status: 404 });
  }

  const entries = await getAllSitemapEntries(site);
  const pages = sitemapPageCount(entries.length);

  if (page >= pages) {
    return new Response("Not found", { status: 404 });
  }

  const start = page * MAX_URLS_PER_SITEMAP;
  const slice = entries.slice(start, start + MAX_URLS_PER_SITEMAP);

  return new Response(renderUrlset(slice), {
    headers: { "Content-Type": "application/xml" },
  });
}
