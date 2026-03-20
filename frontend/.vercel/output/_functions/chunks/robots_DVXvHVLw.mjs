function GET(context) {
  const siteUrl = context.site ?? "http://localhost:4321";
  return new Response(
    `User-agent: *
Allow: /
Disallow: /admin/
Disallow: /auth/

Sitemap: ${siteUrl}sitemap-index.xml
`,
    { headers: { "Content-Type": "text/plain" } }
  );
}

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  GET
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
