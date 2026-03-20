import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';

const $$Login = createComponent(async ($$result, $$props, $$slots) => {
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": "Sign In" }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout py-8"> <nav class="mb-6 text-sm opacity-70"> <a href="/" class="hover:text-[var(--color-accent)]">Home</a> <span class="mx-1">&gt;</span> <span>Sign In</span> </nav> <h1 class="text-2xl sm:text-3xl font-bold mb-2">Sign In</h1> <p class="text-sm opacity-70 mb-8">Choose your authentication method.</p> <div class="max-w-sm"> <label for="username" class="block text-sm font-medium mb-1">Username</label> <input type="text" id="username" class="w-full bg-transparent border border-[var(--color-border)] rounded-md py-2 px-3 text-base mb-4 focus:outline-2 focus:outline-offset-1 focus:outline-dashed focus:outline-[var(--color-accent)]" placeholder="your username"> <!-- Passkey login --> <button id="login-passkey-btn" class="w-full py-3 px-4 bg-[var(--color-accent)] text-white rounded-md text-sm font-medium hover:opacity-80 transition-opacity cursor-pointer mb-3 min-h-12">
Sign in with Passkey
</button> <!-- Divider --> <div class="flex items-center gap-3 my-4"> <hr class="flex-1"> <span class="text-xs opacity-40 uppercase">or</span> <hr class="flex-1"> </div> <!-- TOTP login --> <div id="totp-section"> <label for="totp-code" class="block text-sm font-medium mb-1">Authenticator Code</label> <input type="text" id="totp-code" inputmode="numeric" pattern="[0-9]*" maxlength="6" autocomplete="one-time-code" class="w-full bg-transparent border border-[var(--color-border)] rounded-md py-2 px-3 text-base mb-3 tracking-widest text-center font-mono focus:outline-2 focus:outline-offset-1 focus:outline-dashed focus:outline-[var(--color-accent)]" placeholder="000000"> <button id="login-totp-btn" class="w-full py-3 px-4 border border-[var(--color-border)] rounded-md text-sm font-medium hover:bg-[var(--color-accent)] hover:text-white transition-colors cursor-pointer min-h-12">
Sign in with Google Authenticator
</button> </div> <p class="mt-6 text-sm opacity-60">
First time?
<a href="/auth/register" class="underline decoration-dashed underline-offset-4 hover:text-[var(--color-accent)]">Register a passkey</a> </p> </div> <p id="login-status" class="mt-4 text-sm hidden"></p> </div> ${renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/pages/auth/login.astro?astro&type=script&index=0&lang.ts")} ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/auth/login.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/auth/login.astro";
const $$url = "/auth/login";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Login,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
