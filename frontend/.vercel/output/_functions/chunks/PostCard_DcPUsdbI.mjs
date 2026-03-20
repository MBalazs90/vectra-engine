import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { x as maybeRenderHead, a2 as addAttribute, L as renderTemplate } from './sequence_CwfXmTYq.mjs';
import 'clsx';

const $$PostCard = createComponent(($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$PostCard;
  const {
    title,
    slug,
    excerpt,
    publishedAt,
    tags = [],
    variant = "h2"
  } = Astro2.props;
  function formatDateTime(dateStr) {
    if (!dateStr) return "";
    const d = new Date(dateStr);
    const date = d.toLocaleDateString("en-US", { day: "numeric", month: "short", year: "numeric" });
    const time = d.toLocaleTimeString("en-US", { hour: "2-digit", minute: "2-digit" });
    return `${date} | ${time}`;
  }
  return renderTemplate`${maybeRenderHead()}<li class="my-6"> <a${addAttribute(`/posts/${slug}`, "href")} class="inline-block text-lg font-bold decoration-dashed underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-dashed focus-visible:outline-current" style="color: var(--color-accent);"> ${variant === "h2" ? renderTemplate`<h2 class="text-lg font-bold inline" style="color: inherit;">${title}</h2>` : renderTemplate`<h3 class="text-lg font-bold inline" style="color: inherit;">${title}</h3>`} </a> ${publishedAt && renderTemplate`<div class="flex items-center gap-1.5 text-sm opacity-70 mt-0.5"> <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="18" rx="2" ry="2"></rect><line x1="16" y1="2" x2="16" y2="6"></line><line x1="8" y1="2" x2="8" y2="6"></line><line x1="3" y1="10" x2="21" y2="10"></line></svg> <time${addAttribute(publishedAt, "datetime")} class="italic">${formatDateTime(publishedAt)}</time> </div>`} <p class="mt-1">${excerpt}</p> </li>`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/components/PostCard.astro", void 0);

export { $$PostCard as $ };
