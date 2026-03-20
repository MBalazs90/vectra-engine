/** Get the gate URL prefix. Empty string if no ADMIN_SECRET is set. */
export function gatePrefix(): string {
  const secret = process.env.ADMIN_SECRET || "";
  return secret ? `/gate-${secret}` : "";
}

/** Login URL — goes through gate to set cookie. */
export function loginUrl(): string {
  return `${gatePrefix()}/auth/login`;
}

/** Admin URL — direct path (cookie already set by gate visit). */
export function adminUrl(path = ""): string {
  return `/admin${path}`;
}
