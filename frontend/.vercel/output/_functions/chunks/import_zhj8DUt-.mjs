import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { l as loginUrl, $ as $$AdminLayout } from './gate_DtjVOSSv.mjs';
import { g as getSessionUser } from './admin-auth_XakKPVpc.mjs';

const $$Import = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Import;
  const user = await getSessionUser(Astro2.request.headers.get("cookie"));
  if (!user) return Astro2.redirect(loginUrl());
  return renderTemplate`${renderComponent($$result, "AdminLayout", $$AdminLayout, { "title": "Import Markdown", "description": "Import a .md file as a new post.", "user": user }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div style="max-width: 36rem;"> <!-- Drop zone --> <div id="drop-zone" style="border: 2px dashed var(--color-border); border-radius: var(--radius); padding: 3rem 2rem; text-align: center; cursor: pointer; transition: border-color 0.2s, background 0.2s;"> <svg xmlns="http://www.w3.org/2000/svg" width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" style="margin: 0 auto 1rem; opacity: 0.4;"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path><polyline points="17 8 12 3 7 8"></polyline><line x1="12" y1="3" x2="12" y2="15"></line></svg> <p style="font-size: 0.9375rem; margin-bottom: 0.5rem;">
Drag & drop a <strong>.md</strong> file here
</p> <p style="font-size: 0.8125rem; color: var(--color-muted-foreground);">
or <label for="file-input" style="color: var(--color-primary); cursor: pointer; text-decoration: underline;">browse files</label> </p> <input type="file" id="file-input" accept=".md,.markdown,.mdx,.txt" style="display: none;"> </div> <!-- Preview (hidden until file is loaded) --> <div id="preview-section" style="display: none; margin-top: 1.5rem;"> <div class="card"> <h3 class="text-sm font-semibold mb-3">Post Preview</h3> <div style="margin-bottom: 0.75rem;"> <label for="import-title" class="label">Title</label> <input type="text" id="import-title" class="input"> </div> <div style="margin-bottom: 0.75rem;"> <label for="import-slug" class="label">Slug</label> <input type="text" id="import-slug" class="input"> </div> <div style="margin-bottom: 0.75rem;"> <label for="import-excerpt" class="label">Excerpt</label> <textarea id="import-excerpt" rows="2" class="textarea"></textarea> </div> <div style="margin-bottom: 0.75rem;"> <label class="label">Content preview</label> <div id="import-content-preview" style="border: 1px solid var(--color-border); border-radius: var(--radius); padding: 0.75rem; max-height: 16rem; overflow-y: auto; font-size: 0.8125rem; white-space: pre-wrap; font-family: monospace; background: var(--color-muted); opacity: 0.8;"></div> </div> <div style="margin-bottom: 0.75rem;"> <p style="font-size: 0.75rem; color: var(--color-muted-foreground);" id="import-meta"></p> </div> <div style="display: flex; gap: 0.5rem;"> <button id="import-draft-btn" class="btn-secondary" style="flex: 1;">Import as Draft</button> <button id="import-publish-btn" class="btn-primary" style="flex: 1;">Import & Publish</button> </div> </div> </div> <p id="import-status" style="margin-top: 0.75rem; font-size: 0.875rem; display: none;"></p> </div> ${renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/import.astro?astro&type=script&index=0&lang.ts")} ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/import.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/import.astro";
const $$url = "/admin/posts/import";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Import,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
