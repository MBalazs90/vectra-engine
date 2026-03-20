function GET(context) {
  return new Response("ok", {
    status: 200,
    headers: { "Content-Type": "text/plain" }
  });
}

const _page = /*#__PURE__*/Object.freeze(/*#__PURE__*/Object.defineProperty({
  __proto__: null,
  GET
}, Symbol.toStringTag, { value: 'Module' }));

const page = () => _page;

export { page };
