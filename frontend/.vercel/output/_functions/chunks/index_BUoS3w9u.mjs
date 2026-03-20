import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead, a2 as addAttribute } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { l as loginUrl, $ as $$AdminLayout } from './gate_DtjVOSSv.mjs';
import { g as getSessionUser } from './admin-auth_XakKPVpc.mjs';
import { c as client } from './graphql-client_5BWP2mZC.mjs';
import { P as POSTS_QUERY, C as CATEGORIES_QUERY, T as TAGS_QUERY } from './queries_rxsyeSye.mjs';

const $$Index = createComponent(async ($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$Index;
  const user = await getSessionUser(Astro2.request.headers.get("cookie"));
  if (!user) return Astro2.redirect(loginUrl());
  let postCount = 0;
  let publishedCount = 0;
  let draftCount = 0;
  let categoryCount = 0;
  let tagCount = 0;
  let recentPosts = [];
  try {
    const [allData, pubData, catsData, tagsData] = await Promise.all([
      client.request(POSTS_QUERY, { limit: 5, offset: 0 }),
      client.request(POSTS_QUERY, { status: "PUBLISHED", limit: 1, offset: 0 }),
      client.request(CATEGORIES_QUERY),
      client.request(TAGS_QUERY)
    ]);
    postCount = allData.posts.totalCount;
    recentPosts = allData.posts.nodes;
    publishedCount = pubData.posts.totalCount;
    draftCount = postCount - publishedCount;
    categoryCount = catsData.categories.length;
    tagCount = tagsData.tags.length;
  } catch (e) {
    console.error("Admin dashboard fetch failed:", e);
  }
  const stats = [
    { label: "Total Posts", value: postCount, trend: null, icon: "file-text" },
    { label: "Published", value: publishedCount, badge: "Live", badgeClass: "badge-success", icon: "check-circle" },
    { label: "Drafts", value: draftCount, badge: "Pending", badgeClass: "badge-warning", icon: "edit" },
    { label: "Categories", value: categoryCount, trend: null, icon: "folder" }
  ];
  return renderTemplate`${renderComponent($$result, "AdminLayout", $$AdminLayout, { "title": "Dashboard", "description": "Overview of your blog's content and activity.", "user": user }, { "default": async ($$result2) => renderTemplate`  ${maybeRenderHead()}<div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4 mb-6"> ${stats.map((stat) => renderTemplate`<div class="card"> <div class="card-header"> <span class="card-label">${stat.label}</span> ${stat.badge && renderTemplate`<span${addAttribute(["badge", stat.badgeClass], "class:list")}>${stat.badge}</span>`} </div> <div class="card-value">${stat.value}</div> <div class="card-footer"> ${stat.label === "Total Posts" && `${tagCount} tags used`} ${stat.label === "Published" && "Visible to readers"} ${stat.label === "Drafts" && "Awaiting publication"} ${stat.label === "Categories" && `Organizing ${postCount} posts`} </div> </div>`)} </div>  <div class="card" style="padding: 0;"> <div style="padding: 1.25rem 1.5rem; border-bottom: 1px solid var(--color-border);"> <div style="display: flex; justify-content: space-between; align-items: center;"> <div> <h2 class="text-base font-semibold">Recent Posts</h2> <p class="text-xs text-[var(--color-muted-foreground)] mt-0.5">Latest content across all statuses.</p> </div> <a href="/admin/posts/new" class="btn-primary"> <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"></path><path d="M12 5v14"></path></svg>
New Post
</a> </div> </div> ${recentPosts.length === 0 ? renderTemplate`<div style="padding: 3rem; text-align: center; color: var(--color-muted-foreground);"> <p>No posts yet.</p> <a href="/admin/posts/new" class="btn-primary" style="margin-top: 1rem; display: inline-flex;">
Create your first post
</a> </div>` : renderTemplate`<table class="data-table"> <thead> <tr> <th>Title</th> <th>Status</th> <th>Author</th> <th>Date</th> </tr> </thead> <tbody> ${recentPosts.map((post) => renderTemplate`<tr> <td> <a${addAttribute(`/admin/posts/${post.id || ""}`, "href")} class="font-medium hover:underline">${post.title}</a> </td> <td> <span${addAttribute(["badge", post.status === "PUBLISHED" ? "badge-success" : "badge-warning"], "class:list")}> ${post.status === "PUBLISHED" ? "Published" : "Draft"} </span> </td> <td class="text-[var(--color-muted-foreground)]">${post.author?.displayName || "—"}</td> <td class="text-[var(--color-muted-foreground)]">${post.createdAt?.split("T")[0]}</td> </tr>`)} </tbody> </table>`} </div> ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/index.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/admin/index.astro";
const $$url = "/admin";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$Index,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
