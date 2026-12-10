import { describe, expect, it } from "vitest";
import { markerCitation } from "./markerCitation";

const marker = (cite_template: string | null, system_label = "System") => ({
    system_label,
    cite_template,
    ref_value: "421",
});

describe("markerCitation", () => {
    it("renders a plain citation template", () => {
        expect(markerCitation(marker("AA IV {ref}"))).toBe("AA IV 421");
        expect(markerCitation(marker("B{ref}"))).toBe("B421");
    });

    it("drops node placeholders and their separator", () => {
        expect(markerCitation(marker("{self} · GW 9, {ref}"))).toBe(
            "GW 9, 421",
        );
        expect(markerCitation(marker("{self} · S. {ref}"))).toBe("S. 421");
    });

    it("falls back to the system label when no system text remains", () => {
        expect(markerCitation(marker("{parent} {ref}", "Verse"))).toBe(
            "Verse 421",
        );
        expect(markerCitation(marker("{ref}", "Stephanus"))).toBe(
            "Stephanus 421",
        );
        expect(markerCitation(marker(null, "Line"))).toBe("Line 421");
    });
});
