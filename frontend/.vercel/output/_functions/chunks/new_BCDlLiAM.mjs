import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, b5 as defineScriptVars, a2 as addAttribute, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { l as loginUrl, $ as $$AdminLayout } from './gate_DtjVOSSv.mjs';
import { g as getSessionUser } from './admin-auth_XakKPVpc.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { C as CATEGORIES_QUERY, T as TAGS_QUERY } from './queries_rxsyeSye.mjs';

var __freeze = Object.freeze;
var __defProp = Object.defineProperty;
var __template = (cooked, raw) => __freeze(__defProp(cooked, "raw", { value: __freeze(cooked.slice()) }));
var _a;
const $$New = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$New;
  const user = await getSessionUser(Astro2.request.headers.get("cookie"));
  if (!user) return Astro2.redirect(loginUrl());
  let categories = [];
  let tags = [];
  try {
    const [catData, tagData] = await Promise.all([
      client.request(CATEGORIES_QUERY),
      client.request(TAGS_QUERY)
    ]);
    categories = catData.categories;
    tags = tagData.tags;
  } catch (e) {
  }
  return renderTemplate`${renderComponent($$result, "AdminLayout", $$AdminLayout, { "title": "New Post", "description": "Create a new blog post.", "user": user, "data-astro-cid-evsmad5u": true }, { "default": async ($$result2) => renderTemplate(_a || (_a = __template([" ", '<form id="post-form" class="grid lg:grid-cols-3 gap-6" data-astro-cid-evsmad5u> <!-- Main editor (2/3) --> <div class="lg:col-span-2 space-y-4" data-astro-cid-evsmad5u> <div data-astro-cid-evsmad5u> <label for="title" class="label" data-astro-cid-evsmad5u>Title</label> <input type="text" id="title" class="input" placeholder="Your post title" data-astro-cid-evsmad5u> </div> <div data-astro-cid-evsmad5u> <label for="slug" class="label" data-astro-cid-evsmad5u>Slug</label> <input type="text" id="slug" class="input" placeholder="your-post-slug" data-astro-cid-evsmad5u> </div> <div data-astro-cid-evsmad5u> <label class="label" data-astro-cid-evsmad5u>Content</label> <!-- Custom block buttons (above Milkdown — these insert raw markdown) --> <div style="display: flex; flex-wrap: wrap; gap: 0.25rem; margin-bottom: 0.5rem;" data-astro-cid-evsmad5u> <button type="button" data-insert="qa" class="btn-secondary" style="padding: 0.25rem 0.5rem; font-size: 0.75rem; min-height: auto;" title="Q&A block (:::qa)" data-astro-cid-evsmad5u>Q&A</button> <button type="button" data-insert="summary" class="btn-secondary" style="padding: 0.25rem 0.5rem; font-size: 0.75rem; min-height: auto;" title="Summary box (:::summary)" data-astro-cid-evsmad5u>Summary</button> <button type="button" data-insert="dl" class="btn-secondary" style="padding: 0.25rem 0.5rem; font-size: 0.75rem; min-height: auto;" title="Definition list (:::dl)" data-astro-cid-evsmad5u>Definitions</button> <button type="button" data-insert="note" class="btn-secondary" style="padding: 0.25rem 0.5rem; font-size: 0.75rem; min-height: auto;" title="Note callout (:::note)" data-astro-cid-evsmad5u>Note</button> <div style="width: 1px; background: var(--color-border); margin: 0 0.25rem;" data-astro-cid-evsmad5u></div> <label class="btn-secondary" style="padding: 0.25rem 0.5rem; font-size: 0.75rem; min-height: auto; cursor: pointer;" title="Import .md file" data-astro-cid-evsmad5u> <input type="file" id="import-md" accept=".md,.markdown,.mdx,.txt" style="display: none;" data-astro-cid-evsmad5u> <svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="display:inline;vertical-align:-1px;margin-right:2px;" data-astro-cid-evsmad5u><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" data-astro-cid-evsmad5u></path><polyline points="17 8 12 3 7 8" data-astro-cid-evsmad5u></polyline><line x1="12" y1="3" x2="12" y2="15" data-astro-cid-evsmad5u></line></svg>\nImport .md\n</label> </div> <!-- Milkdown WYSIWYG editor --> <div id="milkdown-editor" style="border: 1px solid var(--color-border); border-radius: var(--radius); min-height: 28rem; overflow: auto;" data-astro-cid-evsmad5u></div> <!-- Hidden textarea to hold the raw markdown for form submission --> <textarea id="content" style="display: none;" data-astro-cid-evsmad5u></textarea> </div> </div> <!-- Sidebar (1/3) --> <div class="space-y-4" data-astro-cid-evsmad5u> <div class="card" data-astro-cid-evsmad5u> <h3 class="text-sm font-semibold mb-3" data-astro-cid-evsmad5u>Publish</h3> <div class="space-y-3" data-astro-cid-evsmad5u> <div data-astro-cid-evsmad5u> <label for="excerpt" class="label" data-astro-cid-evsmad5u>Excerpt</label> <textarea id="excerpt" rows="3" class="textarea" placeholder="Brief description..." data-astro-cid-evsmad5u></textarea> </div> <div data-astro-cid-evsmad5u> <label for="category" class="label" data-astro-cid-evsmad5u>Category</label> <select id="category" class="input" style="cursor: pointer;" data-astro-cid-evsmad5u> <option value="" data-astro-cid-evsmad5u>None</option> ', ` </select> </div> <div data-astro-cid-evsmad5u> <label class="label" data-astro-cid-evsmad5u>Tags</label> <div id="tag-container" style="display: flex; flex-wrap: wrap; gap: 0.375rem; padding: 0.375rem; border: 1px solid var(--color-input); border-radius: var(--radius); min-height: 2.5rem; align-items: center; cursor: text;" onclick="document.getElementById('tag-input')?.focus()" data-astro-cid-evsmad5u> <input type="text" id="tag-input" class="tag-input-field" placeholder="Type and press Enter..." style="border: none; outline: none; background: transparent; font-size: 0.8125rem; flex: 1; min-width: 8rem; padding: 0.125rem 0; color: var(--color-foreground);" autocomplete="off" data-astro-cid-evsmad5u> </div> <div id="tag-suggestions" style="display: none; border: 1px solid var(--color-border); border-radius: var(--radius); margin-top: 0.25rem; max-height: 10rem; overflow-y: auto; background: var(--color-card);" data-astro-cid-evsmad5u></div> </div> <div style="display: flex; gap: 0.5rem;" data-astro-cid-evsmad5u> <button type="submit" class="btn-secondary" style="flex: 1;" data-astro-cid-evsmad5u>Save Draft</button> <button type="button" id="publish-btn" class="btn-primary" style="flex: 1;" data-astro-cid-evsmad5u>Publish</button> </div> </div> </div> <div class="card" data-astro-cid-evsmad5u> <h3 class="text-sm font-semibold mb-2" data-astro-cid-evsmad5u>Custom Blocks</h3> <div style="font-size: 0.75rem; color: var(--color-muted-foreground); line-height: 1.8;" data-astro-cid-evsmad5u>
Use the buttons above the editor or type in the markdown source:<br data-astro-cid-evsmad5u> <code style="background: var(--color-muted); padding: 0.1em 0.3em; border-radius: 3px;" data-astro-cid-evsmad5u>:::summary</code> Summary box<br data-astro-cid-evsmad5u> <code style="background: var(--color-muted); padding: 0.1em 0.3em; border-radius: 3px;" data-astro-cid-evsmad5u>:::qa</code> Q&A list<br data-astro-cid-evsmad5u> <code style="background: var(--color-muted); padding: 0.1em 0.3em; border-radius: 3px;" data-astro-cid-evsmad5u>:::dl</code> Definition list<br data-astro-cid-evsmad5u> <code style="background: var(--color-muted); padding: 0.1em 0.3em; border-radius: 3px;" data-astro-cid-evsmad5u>:::note</code> Note callout<br data-astro-cid-evsmad5u> <span class="opacity-60" data-astro-cid-evsmad5u>Close any block with <code style="background: var(--color-muted); padding: 0.1em 0.3em; border-radius: 3px;" data-astro-cid-evsmad5u>:::</code></span> </div> </div> </div> </form> <p id="form-status" style="margin-top: 0.75rem; font-size: 0.875rem; display: none;" data-astro-cid-evsmad5u></p>  <script>(function(){`, "\n    window.__allTags = allTags;\n  })();<\/script> ", "  "])), maybeRenderHead(), categories.map((cat) => renderTemplate`<option${addAttribute(cat.id, "value")} data-astro-cid-evsmad5u>${cat.name}</option>`), defineScriptVars({ allTags: tags.map((t) => ({ id: t.id, name: t.name, slug: t.slug })) }), renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/new.astro?astro&type=script&index=0&lang.ts")) })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/new.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/new.astro";
const $$url = "/admin/posts/new";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$New,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
