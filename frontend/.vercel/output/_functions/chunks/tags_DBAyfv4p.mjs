import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead, a2 as addAttribute } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { l as loginUrl, $ as $$AdminLayout } from './gate_DtjVOSSv.mjs';
import { g as getSessionUser } from './admin-auth_XakKPVpc.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { T as TAGS_QUERY } from './queries_rxsyeSye.mjs';

const $$Tags = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Tags;
  const user = await getSessionUser(Astro2.request.headers.get("cookie"));
  if (!user) return Astro2.redirect(loginUrl());
  let tags = [];
  try {
    const data = await client.request(TAGS_QUERY);
    tags = data.tags;
  } catch (e) {
    console.error("Failed to fetch tags:", e);
  }
  return renderTemplate`${renderComponent($$result, "AdminLayout", $$AdminLayout, { "title": "Tags", "description": "Manage post tags.", "user": user }, { "default": async ($$result2) => renderTemplate`  ${maybeRenderHead()}<div class="card mb-6"> <h3 class="text-sm font-semibold mb-3">Add Tag</h3> <div style="display: grid; grid-template-columns: 1fr 1fr auto; gap: 0.75rem; align-items: end;"> <div> <label for="tag-name" class="label">Name</label> <input type="text" id="tag-name" class="input" placeholder="Tag name"> </div> <div> <label for="tag-slug" class="label">Slug</label> <input type="text" id="tag-slug" class="input" placeholder="tag-slug"> </div> <button id="add-tag-btn" class="btn-primary">Add</button> </div> <p id="tag-status" style="margin-top: 0.5rem; font-size: 0.875rem; display: none;"></p> </div>  <div class="card" style="padding: 0;"> ${tags.length === 0 ? renderTemplate`<div style="padding: 3rem; text-align: center; color: var(--color-muted-foreground);">
No tags yet.
</div>` : renderTemplate`<table class="data-table"> <thead> <tr> <th>Name</th> <th>Slug</th> <th style="width: 6rem; text-align: right;">Actions</th> </tr> </thead> <tbody> ${tags.map((tag) => renderTemplate`<tr${addAttribute(tag.id, "data-tag-id")}> <td> <span class="tag-display font-medium">${tag.name}</span> <input type="text" class="input tag-edit-name"${addAttribute(tag.name, "value")} style="display:none; max-width: 12rem;"> </td> <td> <span class="tag-display text-[var(--color-muted-foreground)]">#${tag.slug}</span> <input type="text" class="input tag-edit-slug"${addAttribute(tag.slug, "value")} style="display:none; max-width: 12rem;"> </td> <td style="text-align: right;"> <div style="display: inline-flex; gap: 0.25rem;">  <button class="btn-ghost edit-tag-btn" title="Edit tag" style="min-width: 2rem; min-height: 2rem; padding: 0.375rem;"> <svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"></path><path d="m15 5 4 4"></path></svg> </button>  <button class="btn-ghost save-tag-btn" title="Save" style="display:none; min-width: 2rem; min-height: 2rem; padding: 0.375rem; color: oklch(0.5 0.15 154.449);"> <svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"></polyline></svg> </button>  <button class="btn-ghost cancel-tag-btn" title="Cancel" style="display:none; min-width: 2rem; min-height: 2rem; padding: 0.375rem;"> <svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"></path><path d="m6 6 12 12"></path></svg> </button>  <button class="btn-ghost delete-tag-btn"${addAttribute(tag.id, "data-tag-id")}${addAttribute(tag.name, "data-tag-name")} title="Delete tag" style="min-width: 2rem; min-height: 2rem; padding: 0.375rem; color: var(--color-destructive);"> <svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"></path><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path></svg> </button> </div> </td> </tr>`)} </tbody> </table>`} </div>  <dialog id="delete-dialog" style="border: 1px solid var(--color-border); border-radius: var(--radius); padding: 1.5rem; max-width: 24rem; background: var(--color-card); color: var(--color-card-foreground); position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%); margin: 0;"> <h3 style="font-size: 1rem; font-weight: 600; margin-bottom: 0.5rem;">Delete tag?</h3> <p style="font-size: 0.875rem; color: var(--color-muted-foreground); margin-bottom: 1rem;">
This will remove the tag "<span id="delete-tag-name"></span>" from all posts. This cannot be undone.
</p> <div style="display: flex; gap: 0.5rem; justify-content: flex-end;"> <button id="delete-cancel" class="btn-secondary" style="min-height: 2.25rem;">Cancel</button> <button id="delete-confirm" class="btn-primary" style="min-height: 2.25rem; background: var(--color-destructive);">Delete</button> </div> </dialog> ${renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/tags.astro?astro&type=script&index=0&lang.ts")} ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/tags.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/tags.astro";
const $$url = "/admin/tags";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Tags,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
