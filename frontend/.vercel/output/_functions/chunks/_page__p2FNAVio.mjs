import { g as getAllSitemapEntries, s as sitemapPageCount, M as MAX_URLS_PER_SITEMAP, r as renderUrlset } from './sitemap_DUycyORi.mjs';

async function GET(context) {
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
    headers: { "Content-Type": "application/xml" }
  });
}

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  GET
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
