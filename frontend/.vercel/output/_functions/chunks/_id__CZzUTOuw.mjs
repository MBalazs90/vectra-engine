import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, b5 as defineScriptVars, a2 as addAttribute, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { l as loginUrl, $ as $$AdminLayout } from './gate_DtjVOSSv.mjs';
import { g as getSessionUser } from './admin-auth_XakKPVpc.mjs';
import { g as getAuthenticatedClient, c as client } from './graphql-client_5BWP2mZC.mjs';
import { C as CATEGORIES_QUERY, T as TAGS_QUERY } from './queries_rxsyeSye.mjs';

var __freeze = Object.freeze;
var __defProp = Object.defineProperty;
var __template = (cooked, raw) => __freeze(__defProp(cooked, "raw", { value: __freeze(cooked.slice()) }));
var _a;
const $$id = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$id;
  const user = await getSessionUser(Astro2.request.headers.get("cookie"));
  if (!user) return Astro2.redirect(loginUrl());
  const { id } = Astro2.params;
  const POST_BY_ID_QUERY = `
  query PostById($id: String!) {
    postById(id: $id) {
      id title slug contentMarkdown excerpt status
      category { id name slug }
      tags { id name slug }
      publishedAt createdAt
    }
  }
`;
  let post = null;
  let categories = [];
  let tags = [];
  try {
    const authClient = getAuthenticatedClient(Astro2.request.headers.get("cookie"));
    const [postData, catData, tagData] = await Promise.all([
      authClient.request(POST_BY_ID_QUERY, { id }),
      client.request(CATEGORIES_QUERY),
      client.request(TAGS_QUERY)
    ]);
    post = postData.postById;
    categories = catData.categories;
    tags = tagData.tags;
  } catch (e) {
    console.error("Failed to fetch post:", e);
  }
  if (!post) return Astro2.redirect("/admin/posts");
  new Set((post.tags || []).map((t) => t.id));
  return renderTemplate`${renderComponent($$result, "AdminLayout", $$AdminLayout, { "title": `Edit: ${post.title}`, "description": "Edit post.", "user": user, "data-astro-cid-u4qw32gb": true }, { "default": async ($$result2) => renderTemplate(_a || (_a = __template([" ", '<form id="post-form" class="grid lg:grid-cols-3 gap-6" data-astro-cid-u4qw32gb> <input type="hidden" id="post-id"', ' data-astro-cid-u4qw32gb> <!-- Main editor (2/3) --> <div class="lg:col-span-2 space-y-4" data-astro-cid-u4qw32gb> <div data-astro-cid-u4qw32gb> <label for="title" class="label" data-astro-cid-u4qw32gb>Title</label> <input type="text" id="title" class="input"', ' data-astro-cid-u4qw32gb> </div> <div data-astro-cid-u4qw32gb> <label for="slug" class="label" data-astro-cid-u4qw32gb>Slug</label> <input type="text" id="slug" class="input"', ' data-astro-cid-u4qw32gb> </div> <div data-astro-cid-u4qw32gb> <label for="content" class="label" data-astro-cid-u4qw32gb>Content (Markdown)</label> <!-- Milkdown editor --> <div id="milkdown-editor" style="border: 1px solid var(--color-border); border-radius: var(--radius); min-height: 28rem; overflow: auto;" data-astro-cid-u4qw32gb></div> <textarea id="content" style="display: none;" data-astro-cid-u4qw32gb>', '</textarea> </div> </div> <!-- Sidebar (1/3) --> <div class="space-y-4" data-astro-cid-u4qw32gb> <div class="card" data-astro-cid-u4qw32gb> <h3 class="text-sm font-semibold mb-3" data-astro-cid-u4qw32gb>Publish</h3> <div class="space-y-3" data-astro-cid-u4qw32gb> <div style="font-size: 0.8125rem; color: var(--color-muted-foreground);" data-astro-cid-u4qw32gb>\nStatus: <strong style="color: var(--color-foreground);" data-astro-cid-u4qw32gb>', '</strong> </div> <div data-astro-cid-u4qw32gb> <label for="excerpt" class="label" data-astro-cid-u4qw32gb>Excerpt</label> <textarea id="excerpt" rows="3" class="textarea" data-astro-cid-u4qw32gb>', '</textarea> </div> <div data-astro-cid-u4qw32gb> <label for="category" class="label" data-astro-cid-u4qw32gb>Category</label> <select id="category" class="input" style="cursor: pointer;" data-astro-cid-u4qw32gb> <option value="" data-astro-cid-u4qw32gb>None</option> ', ` </select> </div> <div data-astro-cid-u4qw32gb> <label class="label" data-astro-cid-u4qw32gb>Tags</label> <div id="tag-container" style="display: flex; flex-wrap: wrap; gap: 0.375rem; padding: 0.375rem; border: 1px solid var(--color-input); border-radius: var(--radius); min-height: 2.5rem; align-items: center; cursor: text;" onclick="document.getElementById('tag-input')?.focus()" data-astro-cid-u4qw32gb> <input type="text" id="tag-input" placeholder="Type and press Enter..." style="border: none; outline: none; background: transparent; font-size: 0.8125rem; flex: 1; min-width: 8rem; padding: 0.125rem 0; color: var(--color-foreground);" autocomplete="off" data-astro-cid-u4qw32gb> </div> <div id="tag-suggestions" style="display: none; border: 1px solid var(--color-border); border-radius: var(--radius); margin-top: 0.25rem; max-height: 10rem; overflow-y: auto; background: var(--color-card);" data-astro-cid-u4qw32gb></div> </div> <div style="display: flex; gap: 0.5rem;" data-astro-cid-u4qw32gb> <button type="submit" class="btn-secondary" style="flex: 1;" data-astro-cid-u4qw32gb>Save</button> `, ' </div> <button type="button" id="delete-btn" class="btn-secondary" style="width: 100%; color: var(--color-destructive); border-color: var(--color-destructive);" data-astro-cid-u4qw32gb>\nDelete Post\n</button> </div> </div> </div> </form> <p id="form-status" style="margin-top: 0.75rem; font-size: 0.875rem; display: none;" data-astro-cid-u4qw32gb></p> <script>(function(){', "\n    window.__initialMarkdown = initialMarkdown;\n    window.__allTags = allTagsData;\n    window.__initialTags = initialTagsData;\n  })();<\/script> ", " "])), maybeRenderHead(), addAttribute(post.id, "value"), addAttribute(post.title, "value"), addAttribute(post.slug, "value"), post.contentMarkdown, post.status === "PUBLISHED" ? "Published" : "Draft", post.excerpt, categories.map((cat) => renderTemplate`<option${addAttribute(cat.id, "value")}${addAttribute(post.category?.id === cat.id, "selected")} data-astro-cid-u4qw32gb>${cat.name}</option>`), post.status !== "PUBLISHED" ? renderTemplate`<button type="button" id="publish-btn" class="btn-primary" style="flex: 1;" data-astro-cid-u4qw32gb>Publish</button>` : renderTemplate`<button type="button" id="unpublish-btn" class="btn-secondary" style="flex: 1; color: var(--color-destructive); border-color: var(--color-destructive);" data-astro-cid-u4qw32gb>Unpublish</button>`, defineScriptVars({
    initialMarkdown: post.contentMarkdown,
    allTagsData: tags.map((t) => ({ id: t.id, name: t.name, slug: t.slug })),
    initialTagsData: (post.tags || []).map((t) => ({ id: t.id, name: t.name }))
  }), renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/[id].astro?astro&type=script&index=0&lang.ts")) })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/[id].astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/[id].astro";
const $$url = "/admin/posts/[id]";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$id,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
