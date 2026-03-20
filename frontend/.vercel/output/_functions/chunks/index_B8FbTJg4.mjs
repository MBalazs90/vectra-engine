import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead, a2 as addAttribute } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { r as renderScript } from './script_HgbgfcdZ.mjs';
import { l as loginUrl, $ as $$AdminLayout } from './gate_DtjVOSSv.mjs';
import { g as getSessionUser } from './admin-auth_XakKPVpc.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { P as POSTS_QUERY } from './queries_rxsyeSye.mjs';

const $$Index = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Index;
  const user = await getSessionUser(Astro2.request.headers.get("cookie"));
  if (!user) return Astro2.redirect(loginUrl());
  let posts = [];
  let totalCount = 0;
  try {
    const data = await client.request(POSTS_QUERY, { limit: 50, offset: 0 });
    posts = data.posts.nodes;
    totalCount = data.posts.totalCount;
  } catch (e) {
    console.error("Failed to fetch posts:", e);
  }
  return renderTemplate`${renderComponent($$result, "AdminLayout", $$AdminLayout, { "title": "Posts", "description": `${totalCount} total posts.`, "user": user }, { "default": async ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="flex items-center justify-between mb-4"> <div class="tab-list"> <button class="tab active">All (${totalCount})</button> </div> <div style="display: flex; gap: 0.5rem;"> <a href="/admin/posts/import" class="btn-secondary"> <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path><polyline points="17 8 12 3 7 8"></polyline><line x1="12" y1="3" x2="12" y2="15"></line></svg>
Import .md
</a> <a href="/admin/posts/new" class="btn-primary"> <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"></path><path d="M12 5v14"></path></svg>
New Post
</a> </div> </div> <div class="card" style="padding: 0;"> ${posts.length === 0 ? renderTemplate`<div style="padding: 3rem; text-align: center; color: var(--color-muted-foreground);">
No posts found.
</div>` : renderTemplate`<table class="data-table"> <thead> <tr> <th>Title</th> <th>Status</th> <th>Category</th> <th>Created</th> <th style="width: 6rem; text-align: right;">Actions</th> </tr> </thead> <tbody> ${posts.map((post) => renderTemplate`<tr> <td><span class="font-medium">${post.title}</span></td> <td> <span${addAttribute(["badge", post.status === "PUBLISHED" ? "badge-success" : "badge-warning"], "class:list")}> ${post.status === "PUBLISHED" ? "Published" : "Draft"} </span> </td> <td class="text-[var(--color-muted-foreground)]">${post.category?.name || "—"}</td> <td class="text-[var(--color-muted-foreground)]">${post.createdAt?.split("T")[0]}</td> <td style="text-align: right;"> <div style="display: inline-flex; gap: 0.25rem;">  <a${addAttribute(`/admin/posts/${post.id}`, "href")} class="btn-ghost" title="Edit post" style="min-width: 2rem; min-height: 2rem; padding: 0.375rem;"> <svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"></path><path d="m15 5 4 4"></path></svg> </a>  <button class="btn-ghost delete-post-btn"${addAttribute(post.id, "data-post-id")}${addAttribute(post.title, "data-post-title")} title="Delete post" style="min-width: 2rem; min-height: 2rem; padding: 0.375rem; color: var(--color-destructive);"> <svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"></path><path d="m6 6 12 12"></path></svg> </button> </div> </td> </tr>`)} </tbody> </table>`} </div>  <dialog id="delete-dialog" style="border: 1px solid var(--color-border); border-radius: var(--radius); padding: 1.5rem; max-width: 24rem; background: var(--color-card); color: var(--color-card-foreground); position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%); margin: 0;"> <h3 style="font-size: 1rem; font-weight: 600; margin-bottom: 0.5rem;">Delete post?</h3> <p style="font-size: 0.875rem; color: var(--color-muted-foreground); margin-bottom: 1rem;">
This will permanently delete "<span id="delete-post-title"></span>". This action cannot be undone.
</p> <div style="display: flex; gap: 0.5rem; justify-content: flex-end;"> <button id="delete-cancel" class="btn-secondary" style="min-height: 2.25rem;">Cancel</button> <button id="delete-confirm" class="btn-primary" style="min-height: 2.25rem; background: var(--color-destructive);">Delete</button> </div> </dialog> ${renderScript($$result2, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/index.astro?astro&type=script&index=0&lang.ts")} ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/index.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/posts/index.astro";
const $$url = "/admin/posts";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Index,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
