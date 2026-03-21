import { client } from "./graphql-client";
import { POSTS_QUERY, TAGS_QUERY } from "./queries";

export const MAX_URLS_PER_SITEMAP = 50_000;

export interface SitemapEntry {
  loc: string;
  lastmod?: string;
  changefreq?: string;
  priority?: string;
}

/** Fetch every URL that belongs in the sitemap. */
export async function getAllSitemapEntries(site: string): Promise<SitemapEntry[]> {
  const entries: SitemapEntry[] = [
    { loc: `${site}/`, changefreq: "daily", priority: "1.0" },
    { loc: `${site}/posts`, changefreq: "daily", priority: "0.8" },
    { loc: `${site}/tags`, changefreq: "weekly", priority: "0.6" },
    { loc: `${site}/about`, changefreq: "monthly", priority: "0.5" },
    { loc: `${site}/archives`, changefreq: "weekly", priority: "0.5" },
  ];

  try {
    const [postsData, tagsData]: any[] = await Promise.all([
      client.request(POSTS_QUERY, { status: "PUBLISHED", limit: 50000, offset: 0 }),
      client.request(TAGS_QUERY),
    ]);

    for (const post of postsData.posts.nodes) {
      const lastmod = post.publishedAt || post.createdAt;
      entries.push({
        loc: `${site}/posts/${post.slug}`,
        lastmod: lastmod ? new Date(lastmod).toISOString() : undefined,
        changefreq: "monthly",
        priority: "0.7",
      });
    }

    for (const tag of tagsData.tags) {
      entries.push({
        loc: `${site}/tags/${tag.slug}`,
        changefreq: "weekly",
        priority: "0.5",
      });
    }
  } catch (e) {
    console.error("Sitemap: failed to fetch data:", e);
  }

  return entries;
}

/** How many sitemap files are needed for the given entry count. */
export function sitemapPageCount(totalUrls: number): number {
  return Math.max(1, Math.ceil(totalUrls / MAX_URLS_PER_SITEMAP));
}

/** Render a slice of entries as a <urlset> XML string. */
export function renderUrlset(entries: SitemapEntry[]): string {
  const urls = entries.map((e) => {
    let inner = `\n    <loc>${escapeXml(e.loc)}</loc>`;
    if (e.lastmod) inner += `\n    <lastmod>${e.lastmod}</lastmod>`;
    if (e.changefreq) inner += `\n    <changefreq>${e.changefreq}</changefreq>`;
    if (e.priority) inner += `\n    <priority>${e.priority}</priority>`;
    return `  <url>${inner}\n  </url>`;
  });

  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls.join("\n")}
</urlset>`;
}

function escapeXml(s: string): string {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}
