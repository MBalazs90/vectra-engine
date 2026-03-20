const SSR_BACKEND_URL = "http://localhost:3000";
const isServer = typeof window === "undefined";
const GRAPHQL_URL = isServer ? `${SSR_BACKEND_URL}/graphql` : "/graphql";
async function gqlFetch(query, variables = {}, headers = {}) {
  const allHeaders = {
    "Content-Type": "application/json",
    ...headers
  };
  const res = await fetch(GRAPHQL_URL, {
    method: "POST",
    headers: allHeaders,
    body: JSON.stringify({ query, variables })
  });
  const json = await res.json();
  if (json.errors?.length) {
    throw new Error(json.errors[0].message);
  }
  return json.data;
}
const client = {
  request(query, variables = {}) {
    return gqlFetch(query, variables);
  }
};
function getAuthenticatedClient(cookie) {
  return {
    request(query, variables = {}) {
      return gqlFetch(query, variables, { cookie });
    }
  };
}

export { client as c, getAuthenticatedClient as g };
