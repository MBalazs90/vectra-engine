import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';

const $$Register = createComponent(async ($$result, $$props, $$slots) => {
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": "Register" }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout py-8"> <nav class="mb-6 text-sm opacity-70"> <a href="/" class="hover:text-[var(--color-accent)]">Home</a> <span class="mx-1">&gt;</span> <span>Register</span> </nav> <h1 class="text-2xl sm:text-3xl font-bold mb-2">Register Passkey</h1> <p class="text-sm opacity-70 mb-8">Set up a passkey for your admin-created account. No password needed.</p> <div class="max-w-sm"> <label for="username" class="block text-sm font-medium mb-1">Username</label> <input type="text" id="username" class="w-full bg-transparent border border-[var(--color-border)] rounded-md py-2 px-3 text-sm mb-4 focus:outline-2 focus:outline-offset-1 focus:outline-dashed focus:outline-[var(--color-accent)]" placeholder="choose a username"> <label for="display-name" class="block text-sm font-medium mb-1">Display Name</label> <input type="text" id="display-name" class="w-full bg-transparent border border-[var(--color-border)] rounded-md py-2 px-3 text-sm mb-6 focus:outline-2 focus:outline-offset-1 focus:outline-dashed focus:outline-[var(--color-accent)]" placeholder="your name"> <button id="register-btn" class="w-full py-2 px-4 bg-[var(--color-accent)] text-white rounded-md text-sm font-medium hover:opacity-80 transition-opacity cursor-pointer">
Register with Passkey
</button> <p class="mt-6 text-sm opacity-60">
Already registered?
<a href="/auth/login" class="underline decoration-dashed underline-offset-4 hover:text-[var(--color-accent)]">Sign in</a> </p> </div> <p id="register-status" class="mt-4 text-sm hidden"></p> </div> ${renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/pages/auth/register.astro?astro&type=script&index=0&lang.ts")} ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/auth/register.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/auth/register.astro";
const $$url = "/auth/register";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Register,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
