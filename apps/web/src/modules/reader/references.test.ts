import { describe, expect, it } from "vitest";
import { resolveResourceView } from "./references";

describe("resolveResourceView", () => {
    it("opens Referenced by, filtered, for the legacy closeness views", () => {
        expect(resolveResourceView("verbatim")).toEqual({
            view: "referenced_by",
            kinds: ["verbatim"],
        });
        expect(resolveResourceView("allusion")).toEqual({
            view: "referenced_by",
            kinds: ["allusion"],
        });
    });

    it("maps the legacy articles view to the Article kind", () => {
        expect(resolveResourceView("articles")).toEqual({
            view: "referenced_by",
            kinds: ["article"],
        });
    });

    it("passes every other view through unfiltered", () => {
        expect(resolveResourceView("refers_to")).toEqual({
            view: "refers_to",
        });
        expect(resolveResourceView("notes")).toEqual({ view: "notes" });
        expect(resolveResourceView(undefined)).toEqual({ view: undefined });
    });
});
