import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';
import { $ as $$PostCard } from './PostCard_DcPUsdbI.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { P as POSTS_QUERY } from './queries_rxsyeSye.mjs';

const $$Index = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Index;
  let recentPosts = [];
  let totalCount = 0;
  try {
    const data = await client.request(POSTS_QUERY, {
      status: "PUBLISHED",
      limit: 4,
      offset: 0
    });
    recentPosts = data.posts.nodes;
    totalCount = data.posts.totalCount;
  } catch (e) {
    console.error("Failed to fetch posts:", e);
  }
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, {}, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout"> <!-- Hero --> <section class="py-12 sm:py-16"> <h1 class="text-3xl sm:text-4xl font-bold mb-2">Mingalaba <span class="text-nowrap">👋🏻</span></h1> <p class="text-sm sm:text-base opacity-80 leading-relaxed max-w-lg mt-4">
A minimal, responsive and SEO-friendly blog theme. Built with Astro and powered by a Rust GraphQL backend.
</p> <p class="mt-3 text-sm">
Read the blog posts or check the
<a href="/tags" class="underline decoration-dashed underline-offset-4 hover:text-[var(--color-accent)]">
tags page
</a>
for topics.
</p> <a href="/rss.xml" target="_blank" class="inline-flex items-center gap-1 mt-3 text-sm opacity-70 hover:opacity-100 hover:text-[var(--color-accent)] transition-all" title="RSS Feed"> <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 11a9 9 0 0 1 9 9"></path><path d="M4 4a16 16 0 0 1 16 16"></path><circle cx="5" cy="19" r="1"></circle></svg>
RSS Feed
</a> </section> <hr> <!-- Recent Posts --> <section class="py-8"> <h2 class="text-2xl font-bold mb-2">Recent Posts</h2> ${recentPosts.length === 0 ? renderTemplate`<p class="py-8 opacity-60">
No published posts yet.
<a href="/admin" class="underline decoration-dashed underline-offset-4 hover:text-[var(--color-accent)]">
Create one in the admin panel.
</a> </p>` : renderTemplate`<ul> ${recentPosts.map((post) => renderTemplate`${renderComponent($$result2, "PostCard", $$PostCard, { "title": post.title, "slug": post.slug, "excerpt": post.excerpt, "publishedAt": post.publishedAt, "category": post.category, "tags": post.tags })}`)} </ul>`} <div class="text-center mt-8 mb-4"> <a href="/posts" class="link-btn text-base" style="display: inline-flex;">
All Posts
<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"></path><path d="m12 5 7 7-7 7"></path></svg> </a> </div> </section> </div> ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/index.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/index.astro";
const $$url = "";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Index,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
