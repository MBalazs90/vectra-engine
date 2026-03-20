import rss from '@astrojs/rss';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { P as POSTS_QUERY } from './queries_rxsyeSye.mjs';

async function GET(context) {
  let posts = [];
  try {
    const data = await client.request(POSTS_QUERY, {
      status: "PUBLISHED",
      limit: 50,
      offset: 0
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
      content: post.contentHtml
    }))
  });
}

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  GET
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
