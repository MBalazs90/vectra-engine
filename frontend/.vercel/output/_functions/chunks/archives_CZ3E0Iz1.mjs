import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead, a2 as addAttribute } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { P as POSTS_QUERY } from './queries_rxsyeSye.mjs';

const $$Archives = createComponent(async ($$result, $$props, $$slots) => {
  let posts = [];
  try {
    const data = await client.request(POSTS_QUERY, {
      status: "PUBLISHED",
      limit: 1e3,
      offset: 0
    });
    posts = data.posts.nodes;
  } catch (e) {
    console.error("Failed to fetch posts:", e);
  }
  const grouped = /* @__PURE__ */ new Map();
  const monthNames = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December"
  ];
  for (const post of posts) {
    const date = new Date(post.publishedAt || post.createdAt);
    const year = date.getFullYear();
    const month = monthNames[date.getMonth()];
    if (!grouped.has(year)) grouped.set(year, /* @__PURE__ */ new Map());
    const yearMap = grouped.get(year);
    if (!yearMap.has(month)) yearMap.set(month, []);
    yearMap.get(month).push(post);
  }
  const sortedYears = [...grouped.keys()].sort((a, b) => b - a);
  function formatDay(dateStr) {
    const d = new Date(dateStr);
    return d.toLocaleDateString("en-US", { day: "numeric", month: "short" });
  }
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": "Archives" }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout py-8"> <nav class="mb-6 text-sm opacity-70"> <a href="/" class="hover:text-[var(--color-accent)]">Home</a> <span class="mx-1">&gt;</span> <span>Archives</span> </nav> <h1 class="text-2xl sm:text-3xl font-bold mb-6">Archives</h1> ${posts.length === 0 ? renderTemplate`<p class="py-8 opacity-60">No published posts yet.</p>` : renderTemplate`<div> ${sortedYears.map((year) => renderTemplate`<section class="mb-8"> <h2 class="text-xl font-bold mb-4">${year}</h2> ${[...grouped.get(year).entries()].map(([month, monthPosts]) => renderTemplate`<div class="mb-6 ml-4"> <h3 class="text-base font-medium opacity-70 mb-2">${month}</h3> <ul class="space-y-2 ml-4" style="border-left: 2px solid var(--color-border); padding-left: 1rem;"> ${monthPosts.map((post) => renderTemplate`<li class="flex items-baseline gap-3"> <time${addAttribute(post.publishedAt || post.createdAt, "datetime")} class="text-sm opacity-50 shrink-0" style="min-width: 3.5rem;"> ${formatDay(post.publishedAt || post.createdAt)} </time> <a${addAttribute(`/posts/${post.slug}`, "href")} class="hover:text-[var(--color-accent)] transition-colors underline decoration-dashed underline-offset-4"> ${post.title} </a> </li>`)} </ul> </div>`)} </section>`)} </div>`} </div> ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/archives.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/archives.astro";
const $$url = "/archives";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Archives,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
