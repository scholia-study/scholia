import { describe, expect, it } from "vitest";
import { lineMarkerHidden } from "./lineMarkers";

const shown = (system_slug: string, refs: string[], interval: number) =>
    refs.filter(
        (ref_value) => !lineMarkerHidden({ system_slug, ref_value }, interval),
    );

describe("lineMarkerHidden", () => {
    it("shows Bekker column openings and fifth lines at any interval", () => {
        const refs = ["1094a1", "1094a3", "1094a5", "1094a18", "1094b20"];
        for (const interval of [1, 10]) {
            expect(shown("bekker", refs, interval)).toEqual([
                "1094a1",
                "1094a5",
                "1094b20",
            ]);
        }
    });

    it("thins verse lines to the chosen interval", () => {
        const refs = ["1", "2", "5", "10"];
        expect(shown("line", refs, 1)).toEqual(refs);
        expect(shown("line", refs, 5)).toEqual(["1", "5", "10"]);
    });

    it("never thins other systems or non-numeric lines", () => {
        expect(shown("stephanus", ["327b"], 5)).toEqual(["327b"]);
        expect(shown("verse", ["3"], 5)).toEqual(["3"]);
        expect(shown("line", ["prologue"], 5)).toEqual(["prologue"]);
    });
});
