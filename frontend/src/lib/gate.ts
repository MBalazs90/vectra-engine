/** Get the gate URL prefix. Empty string if no ADMIN_SECRET is set. */
export function gatePrefix(): string {
  const secret = import.meta.env.ADMIN_SECRET || "";
  return secret ? `/gate-${secret}` : "";
}

export function loginUrl(): string {
  return `${gatePrefix()}/auth/login`;
}

export function adminUrl(path = ""): string {
  return `${gatePrefix()}/admin${path}`;
}
