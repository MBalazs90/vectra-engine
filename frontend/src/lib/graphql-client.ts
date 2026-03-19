// Server-side (SSR): talk directly to the backend with API key
// Client-side (browser): use relative URL (proxied in dev, same origin in prod)
const SSR_BACKEND_URL =
  import.meta.env.PUBLIC_BACKEND_URL || "http://localhost:3000";
const GRAPHQL_SECRET = import.meta.env.GRAPHQL_SECRET || "";

const isServer = typeof window === "undefined";
const GRAPHQL_URL = isServer
  ? `${SSR_BACKEND_URL}/graphql`
  : "/graphql";

/**
 * Minimal GraphQL client — no dependencies.
 * SSR requests include the X-API-Key header automatically.
 */
async function gqlFetch(
  query: string,
  variables: Record<string, unknown> = {},
  headers: Record<string, string> = {}
): Promise<any> {
  const allHeaders: Record<string, string> = {
    "Content-Type": "application/json",
    ...headers,
  };

  // SSR: attach API key so the backend allows the request
  if (isServer && GRAPHQL_SECRET) {
    allHeaders["x-api-key"] = GRAPHQL_SECRET;
  }

  const res = await fetch(GRAPHQL_URL, {
    method: "POST",
    headers: allHeaders,
    body: JSON.stringify({ query, variables }),
  });

  const json = await res.json();

  if (json.errors?.length) {
    throw new Error(json.errors[0].message);
  }

  return json.data;
}

/** Default client — for public SSR pages (uses API key on server). */
export const client = {
  request(query: string, variables: Record<string, unknown> = {}) {
    return gqlFetch(query, variables);
  },
};

/** Client that forwards a cookie header (for SSR auth checks). */
export function getAuthenticatedClient(cookie: string) {
  return {
    request(query: string, variables: Record<string, unknown> = {}) {
      return gqlFetch(query, variables, { cookie });
    },
  };
}
