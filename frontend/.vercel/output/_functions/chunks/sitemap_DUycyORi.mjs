import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { P as POSTS_QUERY, T as TAGS_QUERY } from './queries_rxsyeSye.mjs';

const MAX_URLS_PER_SITEMAP = 5e4;
async function getAllSitemapEntries(site) {
  const entries = [
    { loc: `${site}/`, changefreq: "daily", priority: "1.0" },
    { loc: `${site}/posts`, changefreq: "daily", priority: "0.8" },
    { loc: `${site}/search`, changefreq: "monthly", priority: "0.4" },
    { loc: `${site}/tags`, changefreq: "weekly", priority: "0.6" }
  ];
  try {
    const [postsData, tagsData] = await Promise.all([
      client.request(POSTS_QUERY, { status: "PUBLISHED", limit: 5e4, offset: 0 }),
      client.request(TAGS_QUERY)
    ]);
    for (const post of postsData.posts.nodes) {
      const lastmod = post.publishedAt || post.createdAt;
      entries.push({
        loc: `${site}/posts/${post.slug}`,
        lastmod: lastmod ? new Date(lastmod).toISOString() : void 0,
        changefreq: "monthly",
        priority: "0.7"
      });
    }
    for (const tag of tagsData.tags) {
      entries.push({
        loc: `${site}/tags?tag=${tag.slug}`,
        changefreq: "weekly",
        priority: "0.5"
      });
    }
  } catch (e) {
    console.error("Sitemap: failed to fetch data:", e);
  }
  return entries;
}
function sitemapPageCount(totalUrls) {
  return Math.max(1, Math.ceil(totalUrls / MAX_URLS_PER_SITEMAP));
}
function renderUrlset(entries) {
  const urls = entries.map((e) => {
    let inner = `
    <loc>${escapeXml(e.loc)}</loc>`;
    if (e.lastmod) inner += `
    <lastmod>${e.lastmod}</lastmod>`;
    if (e.changefreq) inner += `
    <changefreq>${e.changefreq}</changefreq>`;
    if (e.priority) inner += `
    <priority>${e.priority}</priority>`;
    return `  <url>${inner}
  </url>`;
  });
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls.join("\n")}
</urlset>`;
}
function escapeXml(s) {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

export { MAX_URLS_PER_SITEMAP as M, getAllSitemapEntries as g, renderUrlset as r, sitemapPageCount as s };
