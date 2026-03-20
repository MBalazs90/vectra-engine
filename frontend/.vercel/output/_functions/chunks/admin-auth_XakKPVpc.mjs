import { g as getAuthenticatedClient } from './graphql-client_5BWP2mZC.mjs';

const ME_QUERY = `query Me { me { id username displayName role } }`;
async function getSessionUser(cookie) {
  if (!cookie) return null;
  try {
    const client = getAuthenticatedClient(cookie);
    const data = await client.request(ME_QUERY);
    return data?.me ?? null;
  } catch {
    return null;
  }
}

export { getSessionUser as g };
