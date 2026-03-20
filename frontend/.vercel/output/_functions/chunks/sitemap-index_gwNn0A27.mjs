import { g as getAllSitemapEntries, s as sitemapPageCount } from './sitemap_DUycyORi.mjs';

async function GET(context) {
  const site = (context.site ?? "http://localhost:4321").toString().replace(/\/$/, "");
  const entries = await getAllSitemapEntries(site);
  const pages = sitemapPageCount(entries.length);
  const sitemaps = Array.from(
    { length: pages },
    (_, i) => `  <sitemap>
    <loc>${site}/sitemaps/${i}.xml</loc>
  </sitemap>`
  ).join("\n");
  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${sitemaps}
</sitemapindex>`;
  return new Response(xml, {
    headers: { "Content-Type": "application/xml" }
  });
}

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  GET
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
