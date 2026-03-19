import rss from "@astrojs/rss";
import type { APIContext } from "astro";
import { client } from "../lib/graphql-client";
import { POSTS_QUERY } from "../lib/queries";

export async function GET(context: APIContext) {
  let posts: any[] = [];

  try {
    const data: any = await client.request(POSTS_QUERY, {
      status: "PUBLISHED",
      limit: 50,
      offset: 0,
    });
    posts = data.posts.nodes;
  } catch (e) {
    console.error("RSS: failed to fetch posts:", e);
  }

  return rss({
    title: "AstroPaper",
    description: "A minimal, responsive and SEO-friendly blog.",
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
