import {
  startRegistration,
  startAuthentication,
} from "@simplewebauthn/browser";

// Client-side only — use relative URL (proxied to backend)
async function gql(query: string, variables: Record<string, any> = {}) {
  const res = await fetch("/graphql", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    credentials: "include",
    body: JSON.stringify({ query, variables }),
  });
  const json = await res.json();
  if (json.errors) throw new Error(json.errors[0].message);
  return json.data;
}

export async function register(username: string, displayName: string) {
  // Step 1: Begin registration — get challenge from server
  const { beginRegistration: rawOptions } = await gql(
    `mutation BeginRegistration($username: String!, $displayName: String!) {
      beginRegistration(username: $username, displayName: $displayName)
    }`,
    { username, displayName }
  );

  // webauthn-rs wraps everything in { publicKey: { ... } }
  // @simplewebauthn/browser expects the publicKey contents directly
  const options = rawOptions.publicKey ?? rawOptions;

  // Step 2: Create credential via browser WebAuthn API
  const credential = await startRegistration({ optionsJSON: options });

  // Step 3: Complete registration — send credential to server
  const { completeRegistration: result } = await gql(
    `mutation CompleteRegistration($credential: JSON!) {
      completeRegistration(credential: $credential) {
        success
        userId
        username
      }
    }`,
    { credential }
  );

  return result;
}

export async function login(username: string) {
  // Step 1: Begin login — get challenge from server
  const { beginLogin: rawOptions } = await gql(
    `mutation BeginLogin($username: String!) {
      beginLogin(username: $username)
    }`,
    { username }
  );

  // webauthn-rs wraps everything in { publicKey: { ... } }
  const options = rawOptions.publicKey ?? rawOptions;

  // Step 2: Get assertion via browser WebAuthn API
  const credential = await startAuthentication({ optionsJSON: options });

  // Step 3: Complete login — send assertion to server
  const { completeLogin: result } = await gql(
    `mutation CompleteLogin($credential: JSON!) {
      completeLogin(credential: $credential) {
        success
        userId
        username
      }
    }`,
    { credential }
  );

  return result;
}

export async function logout() {
  await gql(`mutation { logout }`);
}

export async function getMe() {
  const { me } = await gql(`query { me { id username displayName role } }`);
  return me;
}
