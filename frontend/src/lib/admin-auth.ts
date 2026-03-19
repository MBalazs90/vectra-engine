import { getAuthenticatedClient } from "./graphql-client";

const ME_QUERY = `query Me { me { id username displayName role } }`;

export interface AuthUser {
  id: string;
  username: string;
  displayName: string;
  role: string;
}

/**
 * Check if the current request has a valid session.
 * Pass `Astro.request.headers.get("cookie")` as the cookie string.
 * Returns the authenticated user or null.
 */
export async function getSessionUser(
  cookie: string | null
): Promise<AuthUser | null> {
  if (!cookie) return null;

  try {
    const client = getAuthenticatedClient(cookie);
    const data: any = await client.request(ME_QUERY);
    return data?.me ?? null;
  } catch {
    return null;
  }
}
