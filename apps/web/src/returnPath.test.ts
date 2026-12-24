import { describe, expect, it } from "vitest";
import { oauthHref, parseReturnPath } from "./returnPath";

describe("parseReturnPath", () => {
    it("keeps a path on this site, with its query and hash", () => {
        const path = "/user/collegia/join/abc?x=1#top";
        expect(parseReturnPath(path)).toBe(path);
    });

    it.each([
        undefined,
        42,
        "",
        "user/collegia",
        "https://evil.com",
        "javascript:alert(1)",
        "//evil.com",
        "/\\evil.com",
        "/\t/evil.com",
    ])("drops %j", (value) => {
        expect(parseReturnPath(value)).toBeUndefined();
    });
});

describe("oauthHref", () => {
    it("carries the encoded return path only when there is one", () => {
        expect(oauthHref("github", "/a?b=c")).toMatch(
            /\/api\/auth\/github\?redirect=%2Fa%3Fb%3Dc$/,
        );
        expect(oauthHref("google", undefined)).toMatch(/\/api\/auth\/google$/);
    });
});
