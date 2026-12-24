import config from "./config";

const PLACEHOLDER_ORIGIN = "http://scholia.invalid";

/**
 * Accepts only a path on this site. The value comes from the URL, so anything
 * that could resolve to another origin (`//evil.com`, `/\evil.com`) is dropped.
 */
export function parseReturnPath(value: unknown): string | undefined {
    if (typeof value !== "string" || !value.startsWith("/")) return undefined;
    try {
        const { origin } = new URL(value, PLACEHOLDER_ORIGIN);
        return origin === PLACEHOLDER_ORIGIN ? value : undefined;
    } catch {
        return undefined;
    }
}

export function oauthHref(
    provider: "github" | "google",
    returnPath: string | undefined,
): string {
    const query = returnPath
        ? `?${new URLSearchParams({ redirect: returnPath })}`
        : "";
    return `${config.API_BASE_URL}/api/auth/${provider}${query}`;
}
