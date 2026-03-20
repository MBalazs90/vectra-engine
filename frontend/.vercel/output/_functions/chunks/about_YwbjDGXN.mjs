import { c as createComponent } from './astro-component_BDaSEuaQ.mjs';
import 'piccolore';
import { L as renderTemplate, x as maybeRenderHead } from './sequence_CwfXmTYq.mjs';
import { r as renderComponent } from './entrypoint_BU1jTPp_.mjs';
import { $ as $$BaseLayout } from './BaseLayout_ZWxP7vN-.mjs';

const $$About = createComponent(($$result, $$props, $$slots) => {
  const Astro2 = $$result.createAstro($$props, $$slots);
  Astro2.self = $$About;
  return renderTemplate`${renderComponent($$result, "BaseLayout", $$BaseLayout, { "title": "About" }, { "default": ($$result2) => renderTemplate` ${maybeRenderHead()}<div class="app-layout py-8"> <nav class="mb-6 text-sm opacity-70"> <a href="/" class="hover:text-[var(--color-accent)]">Home</a> <span class="mx-1">&gt;</span> <span>About</span> </nav> <article class="app-prose"> <h1 style="font-size: 1.75rem; font-weight: 700; margin-bottom: 1rem;">About</h1> <p>
AstroPaper is a minimal, responsive, accessible and SEO-friendly blog theme.
        This theme follows best practices and provides accessibility out of the box.
        Light and dark mode are supported by default. Moreover, additional color schemes
        can also be configured.
</p> <p>
This blog is built with <a href="https://astro.build/">Astro</a> on the frontend
        and a <a href="https://www.rust-lang.org/">Rust</a> GraphQL backend powered by
<a href="https://github.com/tokio-rs/axum">Axum</a> and
<a href="https://github.com/async-graphql/async-graphql">async-graphql</a>.
</p> <h2>Tech Stack</h2> <ul> <li>Frontend — Astro + Tailwind CSS</li> <li>Backend — Rust, Axum, async-graphql</li> <li>Database — SQLite (libsql) / Cloudflare D1</li> <li>Auth — WebAuthn passkeys + Google Authenticator (TOTP)</li> <li>Search — Pinecone vector search + OpenAI embeddings</li> <li>Editor — Milkdown WYSIWYG markdown editor</li> </ul> <h2>Features</h2> <ul> <li>Fully responsive and accessible</li> <li>SEO-friendly with canonical tags, sitemap, RSS, robots.txt</li> <li>Light &amp; dark mode</li> <li>Automated image optimization (WebP/AVIF)</li> <li>Semantic HTML for AI-scannable content</li> <li>Mobile-first with 48px tap targets</li> </ul> </article> </div> ` })}`;
}, "/Users/balazs/Documents/blog-engine/frontend/src/pages/about.astro", void 0);

const $$file = "/Users/balazs/Documents/blog-engine/frontend/src/pages/about.astro";
const $$url = "/about";

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  default: $$About,
  file: $$file,
  url: $$url
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
