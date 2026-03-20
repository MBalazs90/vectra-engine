import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { x as maybeRenderHead, a2 as addAttribute, L as renderTemplate } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';
import { $ as $$PostCard } from './PostCard_DcPUsdbI.mjs';
import 'clsx';
import { c as client } from './graphql-client_5BWP2mZC.mjs';

const $$SearchBar = createComponent(($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$SearchBar;
  const { query = "" } = Astro2.props;
  return renderTemplate`${maybeRenderHead()}<form action="/search" method="GET" class="relative"> <label for="search-input" class="sr-only">Search</label> <input type="text" id="search-input" name="q"${addAttribute(query, "value")} placeholder="Search for anything..." autocomplete="off" class="w-full min-h-12 bg-transparent border border-[var(--color-border)] rounded-md py-3 px-4 pr-14 text-base placeholder:opacity-50 focus:outline-2 focus:outline-offset-1 focus:outline-dashed focus:outline-[var(--color-accent)] transition-colors"> <button type="submit" class="tap-target absolute right-1 top-1/2 -translate-y-1/2 opacity-60 hover:opacity-100 hover:text-[var(--color-accent)] transition-all cursor-pointer" aria-label="Search"> <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"></circle><line x1="21" y1="21" x2="16.65" y2="16.65"></line></svg> </button> </form>`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/components/SearchBar.astro", void 0);

const $$Search = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Search;
  const SEARCH_QUERY = `
  query Search($query: String!, $limit: Int) {
    search(query: $query, limit: $limit) {
      post {
        title
        slug
        excerpt
        author { displayName }
        category { name slug }
        tags { name slug }
        publishedAt
      }
      score
    }
  }
`;
  const url = new URL(Astro2.request.url);
  const query = url.searchParams.get("q") || "";
  let results = [];
  if (query) {
    try {
      const data = await client.request(SEARCH_QUERY, {
        query,
        limit: 20
      });
      results = data.search;
    } catch (e) {
      console.error("Search failed:", e);
    }
  }
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": "Search" }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout py-8"> <!-- Breadcrumb --> <nav class="mb-6 text-sm opacity-70"> <a href="/" class="hover:text-[var(--color-accent)]">Home</a> <span class="mx-1">&gt;</span> <span>Search</span> </nav> <h1 class="text-2xl sm:text-3xl font-bold mb-6">Search</h1> ${renderComponent($$result2, "SearchBar", $$SearchBar, { "query": query })} ${query && renderTemplate`<div class="mt-8"> <p class="text-sm opacity-60 mb-4">
Found ${results.length} result${results.length !== 1 ? "s" : ""} for
          "<strong class="opacity-100">${query}</strong>"
</p> ${results.length === 0 ? renderTemplate`<p class="py-8 opacity-60 text-center">
No articles match your search.
</p>` : renderTemplate`<ul> ${results.map((result) => renderTemplate`${renderComponent($$result2, "PostCard", $$PostCard, { "title": result.post.title, "slug": result.post.slug, "excerpt": result.post.excerpt, "publishedAt": result.post.publishedAt, "tags": result.post.tags, "variant": "h3" })}`)} </ul>`} </div>`} </div> ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/search.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/search.astro";
const $$url = "/search";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Search,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
