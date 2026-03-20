import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { l as loginUrl, $ as $$AdminLayout } from './gate_DtjVOSSv.mjs';
import { g as getSessionUser } from './admin-auth_XakKPVpc.mjs';

const $$Settings = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Settings;
  const user = await getSessionUser(Astro2.request.headers.get("cookie"));
  if (!user) return Astro2.redirect(loginUrl());
  return renderTemplate`${renderComponent($$result, "AdminLayout", $$AdminLayout, { "title": "Settings", "description": "Configure your account and blog.", "user": user }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="grid lg:grid-cols-2 gap-6"> <!-- General settings --> <div class="card"> <h3 class="text-sm font-semibold mb-4">General</h3> <div class="space-y-4" style="max-width: 24rem;"> <div> <label class="label">Site Title</label> <input type="text" class="input" value="AstroPaper"> </div> <div> <label class="label">Site Description</label> <textarea class="textarea" rows="2">A minimal, responsive and SEO-friendly blog.</textarea> </div> <button class="btn-primary">Save Changes</button> </div> </div> <!-- TOTP / Google Authenticator --> <div class="card"> <h3 class="text-sm font-semibold mb-1">Google Authenticator (TOTP)</h3> <p style="font-size: 0.75rem; color: var(--color-muted-foreground); margin-bottom: 1rem;">
Use an authenticator app as an alternative login method alongside passkeys.
</p> <!-- Setup state: not yet configured --> <div id="totp-setup-section"> <button id="totp-setup-btn" class="btn-primary">
Set up Authenticator
</button> </div> <!-- QR code display (hidden until setup starts) --> <div id="totp-qr-section" style="display: none;"> <p style="font-size: 0.8125rem; margin-bottom: 0.75rem;">
Scan this QR code with Google Authenticator, Authy, or any TOTP app:
</p> <img id="totp-qr-img" alt="TOTP QR Code" style="width: 200px; height: 200px; border-radius: var(--radius); border: 1px solid var(--color-border);"> <details style="margin-top: 0.75rem; font-size: 0.75rem;"> <summary style="cursor: pointer; color: var(--color-muted-foreground);">Manual entry key</summary> <code id="totp-secret-display" style="display: block; margin-top: 0.5rem; padding: 0.5rem; background: var(--color-muted); border-radius: var(--radius); word-break: break-all; font-size: 0.75rem;"></code> </details> <div style="margin-top: 1rem;"> <label class="label">Enter the 6-digit code to confirm</label> <div style="display: flex; gap: 0.5rem;"> <input type="text" id="totp-confirm-code" inputmode="numeric" pattern="[0-9]*" maxlength="6" autocomplete="one-time-code" class="input" style="max-width: 10rem; text-align: center; letter-spacing: 0.2em; font-family: monospace;" placeholder="000000"> <button id="totp-confirm-btn" class="btn-primary">Verify</button> </div> </div> </div> <!-- TOTP active state (hidden until we detect it's enabled) --> <div id="totp-active-section" style="display: none;"> <p style="font-size: 0.8125rem; color: var(--color-muted-foreground); margin-bottom: 0.75rem;">
Authenticator is <strong style="color: oklch(0.5 0.15 154.449);">enabled</strong>. You can sign in with a 6-digit code.
</p> <button id="totp-disable-btn" class="btn-secondary" style="color: var(--color-destructive); border-color: var(--color-destructive);">
Disable Authenticator
</button> </div> <p id="totp-status" style="margin-top: 0.75rem; font-size: 0.8125rem; display: none;"></p> </div> </div> ${renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/settings.astro?astro&type=script&index=0&lang.ts")} ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/settings.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/settings.astro";
const $$url = "/admin/settings";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Settings,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
