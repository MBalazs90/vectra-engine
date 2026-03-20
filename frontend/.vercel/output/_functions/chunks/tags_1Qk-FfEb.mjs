import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead, F as Fragment, a2 as addAttribute } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';
import { $ as $$PostCard } from './PostCard_DcPUsdbI.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { T as TAGS_QUERY, P as POSTS_QUERY } from './queries_rxsyeSye.mjs';

const $$Tags = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Tags;
  const url = new URL(Astro2.request.url);
  const selectedTag = url.searchParams.get("tag") || "";
  let tags = [];
  let filteredPosts = [];
  try {
    const data = await client.request(TAGS_QUERY);
    tags = data.tags;
    if (selectedTag) {
      const postsData = await client.request(POSTS_QUERY, {
        status: "PUBLISHED",
        tagSlug: selectedTag,
        limit: 50,
        offset: 0
      });
      filteredPosts = postsData.posts.nodes;
    }
  } catch (e) {
    console.error("Failed to fetch tags:", e);
  }
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": selectedTag ? `Tag: ${selectedTag}` : "Tags" }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout py-8"> <!-- Breadcrumb --> <nav class="mb-6 text-sm opacity-70"> <a href="/" class="hover:text-[var(--color-accent)]">Home</a> <span class="mx-1">&gt;</span> ${selectedTag ? renderTemplate`${renderComponent($$result2, "Fragment", Fragment, {}, { "default": async ($$result3) => renderTemplate` <a href="/tags" class="hover:text-[var(--color-accent)]">Tags</a> <span class="mx-1">&gt;</span> <span>${selectedTag}</span> ` })}` : renderTemplate`<span>Tags</span>`} </nav> ${selectedTag ? renderTemplate`${renderComponent($$result2, "Fragment", Fragment, {}, { "default": async ($$result3) => renderTemplate` <h1 class="text-2xl sm:text-3xl font-bold mb-6">
Tag: <span class="text-[var(--color-accent)]">#${selectedTag}</span> </h1> ${filteredPosts.length === 0 ? renderTemplate`<p class="py-8 opacity-60">No posts with this tag.</p>` : renderTemplate`<ul> ${filteredPosts.map((post) => renderTemplate`${renderComponent($$result3, "PostCard", $$PostCard, { "title": post.title, "slug": post.slug, "excerpt": post.excerpt, "publishedAt": post.publishedAt, "tags": post.tags })}`)} </ul>`}` })}` : renderTemplate`${renderComponent($$result2, "Fragment", Fragment, {}, { "default": async ($$result3) => renderTemplate` <h1 class="text-2xl sm:text-3xl font-bold mb-6">Tags</h1> ${tags.length === 0 ? renderTemplate`<p class="py-8 opacity-60">No tags yet.</p>` : renderTemplate`<div class="flex flex-wrap gap-4"> ${tags.map((tag) => renderTemplate`<a${addAttribute(`/tags?tag=${tag.slug}`, "href")} class="tag-link text-base"> <span class="text-[var(--color-accent)]">#</span>${tag.name} </a>`)} </div>`}` })}`} </div> ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/tags.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/tags.astro";
const $$url = "/tags";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Tags,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
