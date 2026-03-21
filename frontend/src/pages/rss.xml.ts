import rss from "@astrojs/rss";
import type { APIContext } from "astro";
import { client } from "../lib/graphql-client";
import { POSTS_QUERY } from "../lib/queries";

export async function GET(context: APIContext) {
  let posts: any[] = [];
  let siteName = "AstroPaper";
  let siteDescription = "A minimal, responsive and SEO-friendly blog.";

  try {
    const [postsData, settingsData]: any[] = await Promise.all([
      client.request(POSTS_QUERY, { status: "PUBLISHED", limit: 50, offset: 0 }),
      client.request(`query { siteSettings { siteTitle siteDescription } }`),
    ]);
    posts = postsData.posts.nodes;
    siteName = settingsData.siteSettings.siteTitle || siteName;
    siteDescription = settingsData.siteSettings.siteDescription || siteDescription;
  } catch (e) {
    console.error("RSS: failed to fetch data:", e);
  }

  return rss({
    title: siteName,
    description: siteDescription,
    site: context.site ?? "http://localhost:4321",
    items: posts.map((post) => ({
      title: post.title,
      description: post.excerpt,
      pubDate: post.publishedAt ? new Date(post.publishedAt) : new Date(post.createdAt),
      link: `/posts/${post.slug}/`,
      content: post.contentHtml,
    })),
  });
}
