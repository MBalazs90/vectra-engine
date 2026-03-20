import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead, a2 as addAttribute } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';
import { $ as $$PostCard } from './PostCard_DcPUsdbI.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { P as POSTS_QUERY } from './queries_rxsyeSye.mjs';

const $$Index = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Index;
  const url = new URL(Astro2.request.url);
  const page = parseInt(url.searchParams.get("page") || "1");
  const limit = 10;
  const offset = (page - 1) * limit;
  let posts = [];
  let totalCount = 0;
  let hasNextPage = false;
  try {
    const data = await client.request(POSTS_QUERY, {
      status: "PUBLISHED",
      limit,
      offset
    });
    posts = data.posts.nodes;
    totalCount = data.posts.totalCount;
    hasNextPage = data.posts.hasNextPage;
  } catch (e) {
    console.error("Failed to fetch posts:", e);
  }
  const totalPages = Math.ceil(totalCount / limit);
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": "Posts" }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout py-8"> <!-- Breadcrumb --> <nav class="mb-6 text-sm opacity-70"> <a href="/" class="hover:text-[var(--color-accent)]">Home</a> <span class="mx-1">&gt;</span> <span>Posts</span> </nav> <h1 class="text-2xl sm:text-3xl font-bold mb-6">Posts</h1> ${posts.length === 0 ? renderTemplate`<p class="py-8 opacity-60">No published posts yet.</p>` : renderTemplate`<ul> ${posts.map((post) => renderTemplate`${renderComponent($$result2, "PostCard", $$PostCard, { "title": post.title, "slug": post.slug, "excerpt": post.excerpt, "publishedAt": post.publishedAt, "category": post.category, "tags": post.tags, "variant": "h2" })}`)} </ul>`}  ${totalPages > 1 && renderTemplate`<nav class="flex items-center justify-center gap-4 mt-8 text-sm"> ${page > 1 ? renderTemplate`<a${addAttribute(`/posts?page=${page - 1}`, "href")} class="link-btn"> <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 18 9 12 15 6"></polyline></svg>
Prev
</a>` : renderTemplate`<span class="opacity-30 flex items-center gap-1"> <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 18 9 12 15 6"></polyline></svg>
Prev
</span>`} <span class="opacity-60">${page} / ${totalPages}</span> ${hasNextPage ? renderTemplate`<a${addAttribute(`/posts?page=${page + 1}`, "href")} class="link-btn">
Next
<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"></polyline></svg> </a>` : renderTemplate`<span class="opacity-30 flex items-center gap-1">
Next
<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"></polyline></svg> </span>`} </nav>`} </div> ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/posts/index.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/posts/index.astro";
const $$url = "/posts";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Index,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
