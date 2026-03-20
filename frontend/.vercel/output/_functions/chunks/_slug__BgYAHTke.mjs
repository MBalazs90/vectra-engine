import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, a2 as addAttribute, b4 as unescapeHTML, b6 as renderSlot, x as maybeRenderHead, F as Fragment } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { a as POST_BY_SLUG_QUERY } from './queries_rxsyeSye.mjs';

var __freeze = Object.freeze;
var __defProp = Object.defineProperty;
var __template = (cooked, raw) => __freeze(__defProp(cooked, "raw", { value: __freeze(cooked.slice()) }));
var _a, _b;
const $$PostLayout = createComponent(($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$PostLayout;
  const { title, slug, author, publishedAt, modifiedAt, category, tags = [], seoTitle, metaDescription, jsonLd, ogImageAlt } = Astro2.props;
  const siteUrl = (Astro2.site ?? "http://localhost:4321").toString().replace(/\/$/, "");
  const canonicalURL = slug ? `${siteUrl}/posts/${slug}` : void 0;
  const postUrl = slug ? `${siteUrl}/posts/${slug}` : siteUrl;
  const encodedUrl = encodeURIComponent(postUrl);
  const encodedTitle = encodeURIComponent(title);
  function formatDateTime(dateStr) {
    if (!dateStr) return "";
    const d = new Date(dateStr);
    const date = d.toLocaleDateString("en-US", {
      day: "numeric",
      month: "short",
      year: "numeric"
    });
    const time = d.toLocaleTimeString("en-US", {
      hour: "2-digit",
      minute: "2-digit"
    });
    return `${date} | ${time}`;
  }
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": seoTitle || title, "description": metaDescription, "canonicalURL": canonicalURL }, { "default": ($$result2) => renderTemplate(_b || (_b = __template(["", '<meta property="og:title"', "> ", '<meta property="og:type" content="article"> <meta property="og:url"', "> ", "", '<meta name="twitter:card" content="summary_large_image"> <meta name="twitter:title"', "> ", "", '<div class="app-layout py-8"> <!-- Go back --> <button onclick="history.back()" class="link-btn mb-4 opacity-70 cursor-pointer"> <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 18 9 12 15 6"></polyline></svg>\nGo back\n</button> <article> <!-- Title --> <h1 class="text-2xl sm:text-3xl font-bold leading-snug mb-3" style="color: var(--color-accent);"> ', " </h1> <!-- Datetime --> ", ' <hr class="my-6"> <!-- Content --> <div class="app-prose"> ', " </div> </article> <!-- ═══ Post footer sections ═══ --> <!-- Tags --> ", ' <!-- Share + Back to Top row --> <div class="flex flex-wrap items-start justify-between gap-4 my-6"> <!-- Share this post on --> <div> <p class="text-sm italic opacity-80 mb-2">Share this post on:</p> <div class="flex flex-wrap items-center gap-1"> ', ` </div> </div> <!-- Back to Top --> <button class="link-btn text-sm cursor-pointer mt-6" onclick="window.scrollTo({top:0,behavior:'smooth'})"> <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="18 15 12 9 6 15"></polyline></svg>
Back to Top
</button> </div> <hr class="my-6"> <!-- Giscus: reactions + comments --> <div id="giscus-container" class="my-8"> <script src="https://giscus.app/client.js" data-repo="OWNER/REPO" data-repo-id="" data-category="Announcements" data-category-id="" data-mapping="pathname" data-strict="0" data-reactions-enabled="1" data-emit-metadata="0" data-input-position="top" data-theme="preferred_color_scheme" data-lang="en" data-loading="lazy" crossorigin="anonymous" async><\/script> </div> <hr class="my-6" style="border-style: dashed;"> <!-- Previous / Next post nav (placeholder — needs data from parent) --> <!--
    <div class="flex justify-between items-start gap-4 my-6">
      <div>
        <span class="flex items-center gap-1 text-sm opacity-70">
          <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 18 9 12 15 6"/></svg>
          Previous Post
        </span>
        <a href="#" class="text-sm" style="color: var(--color-accent);">Post title here</a>
      </div>
      <div class="text-right">
        <span class="flex items-center justify-end gap-1 text-sm opacity-70">
          Next Post
          <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"/></svg>
        </span>
        <a href="#" class="text-sm" style="color: var(--color-accent);">Post title here</a>
      </div>
    </div>
    --> </div>  `, " "])), jsonLd && renderTemplate(_a || (_a = __template(['<script type="application/ld+json">', "<\/script>"])), unescapeHTML(jsonLd)), addAttribute(seoTitle || title, "content"), metaDescription && renderTemplate`<meta property="og:description"${addAttribute(metaDescription, "content")}>`, addAttribute(postUrl, "content"), publishedAt && renderTemplate`<meta property="article:published_time"${addAttribute(publishedAt, "content")}>`, author && renderTemplate`<meta property="article:author"${addAttribute(author, "content")}>`, addAttribute(seoTitle || title, "content"), metaDescription && renderTemplate`<meta name="twitter:description"${addAttribute(metaDescription, "content")}>`, maybeRenderHead(), title, publishedAt && renderTemplate`<div class="flex items-center gap-2 opacity-70 mb-1"> <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="18" rx="2" ry="2"></rect><line x1="16" y1="2" x2="16" y2="6"></line><line x1="8" y1="2" x2="8" y2="6"></line><line x1="3" y1="10" x2="21" y2="10"></line></svg> <time${addAttribute(publishedAt, "datetime")} class="text-sm">${formatDateTime(publishedAt)}</time> </div>`, renderSlot($$result2, $$slots["default"]), tags.length > 0 && renderTemplate`<div class="flex flex-wrap gap-4 mt-10 mb-6"> ${tags.map((tag) => renderTemplate`<a${addAttribute(`/tags?tag=${tag.slug}`, "href")} class="tag-link"> <span class="text-[var(--color-accent)]">#</span>${tag.name} </a>`)} </div>`, [
    { href: `https://wa.me/?text=${encodedTitle}%20${encodedUrl}`, label: "WhatsApp", svg: '<path stroke="none" d="M0 0h24v24H0z" fill="none"/><path d="M3 21l1.65 -3.8a9 9 0 1 1 3.4 2.9l-5.05 .9"/><path d="M9 10a.5 .5 0 0 0 1 0v-1a.5 .5 0 0 0 -1 0v1a5 5 0 0 0 5 5h1a.5 .5 0 0 0 0 -1h-1a.5 .5 0 0 0 0 1"/>' },
    { href: `https://www.facebook.com/sharer/sharer.php?u=${encodedUrl}`, label: "Facebook", svg: '<path d="M18 2h-3a5 5 0 0 0-5 5v3H7v4h3v8h4v-8h3l1-4h-4V7a1 1 0 0 1 1-1h3z" />' },
    { href: `https://x.com/intent/tweet?text=${encodedTitle}&url=${encodedUrl}`, label: "X", svg: '<path d="M4 4l11.733 16h4.267l-11.733-16z" /><path d="M4 20l6.768-6.768m2.46-2.46L20 4" />' },
    { href: `https://t.me/share/url?url=${encodedUrl}&text=${encodedTitle}`, label: "Telegram", svg: '<path stroke="none" d="M0 0h24v24H0z" fill="none"/><path d="M15 10l-4 4l6 6l4 -16l-18 7l4 2l2 6l3 -4"/>' },
    { href: `https://pinterest.com/pin/create/button/?url=${encodedUrl}&description=${encodedTitle}`, label: "Pinterest", svg: '<path stroke="none" d="M0 0h24v24H0z" fill="none"/><line x1="8" y1="20" x2="12" y2="11"/><path d="M10.7 14c.437 1.263 1.43 2 2.55 2c2.071 0 3.75 -1.554 3.75 -4a5 5 0 1 0 -9.7 1.7"/><circle cx="12" cy="12" r="9"/>' },
    { href: `mailto:?subject=${encodedTitle}&body=${encodedUrl}`, label: "Email", svg: '<path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z" /><polyline points="22,6 12,13 2,6" />' }
  ].map(({ href, label, svg }) => renderTemplate`<a${addAttribute(href, "href")}${addAttribute(href.startsWith("mailto") ? void 0 : "_blank", "target")}${addAttribute(href.startsWith("mailto") ? void 0 : "noopener noreferrer", "rel")} class="group p-2 hover:rotate-6 sm:p-1"${addAttribute(`Share on ${label}`, "title")}> <svg xmlns="http://www.w3.org/2000/svg" class="inline-block fill-transparent stroke-current stroke-2 opacity-90 group-hover:fill-transparent" width="22" height="22" viewBox="0 0 24 24" stroke-linecap="round" stroke-linejoin="round">${unescapeHTML(svg)}</svg> <span class="sr-only">Share on ${label}</span> </a>`), renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/layouts/PostLayout.astro?astro&type=script&index=0&lang.ts")) })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/layouts/PostLayout.astro", void 0);

const $$slug = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$slug;
  const { slug } = Astro2.params;
  let post = null;
  try {
    const data = await client.request(POST_BY_SLUG_QUERY, { slug });
    post = data.post;
  } catch (e) {
    console.error("Failed to fetch post:", e);
  }
  if (!post) {
    return Astro2.redirect("/404");
  }
  return renderTemplate`${renderComponent($$result, "PostLayout", $$PostLayout, { "title": post.title, "slug": post.slug, "author": post.author?.displayName, "publishedAt": post.publishedAt, "modifiedAt": post.updatedAt, "category": post.category, "tags": post.tags, "seoTitle": post.seoTitle, "metaDescription": post.metaDescription, "jsonLd": post.jsonLd, "ogImageAlt": post.ogImageAlt }, { "default": async ($$result2) => renderTemplate` ${renderComponent($$result2, "Fragment", Fragment, {}, { "default": async ($$result3) => renderTemplate`${unescapeHTML(post.contentHtml)}` })} ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/posts/[slug].astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/posts/[slug].astro";
const $$url = "/posts/[slug]";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$slug,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
