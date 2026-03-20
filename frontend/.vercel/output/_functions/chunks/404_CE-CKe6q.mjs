import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';

const $$404 = createComponent(($$result, $$props, $$slots) => {
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": "404 Not Found" }, { "default": ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout flex flex-col items-center justify-center py-24 text-center"> <span class="text-8xl sm:text-9xl font-bold text-[var(--color-accent)] opacity-80">
404
</span> <p class="text-xl mt-4 opacity-60">( ╯°□°)╯ ┻━┻</p> <p class="mt-4 opacity-70">Page Not Found</p> <a href="/" class="mt-8 link-btn text-sm"> <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 18 9 12 15 6"></polyline></svg>
Go back home
</a> </div> ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/404.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/404.astro";
const $$url = "/404";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$404,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
