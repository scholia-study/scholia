import { describe, expect, it } from "vitest";
import type { LibraryGroup, LibraryWork } from "../../api/model";
import {
    filterLibrary,
    filterOptions,
    type LibraryFilter,
    NO_FILTER,
} from "./filter";

function work(title: string, year: number | null): LibraryWork {
    return {
        co_authors: [],
        publication_year: year,
        title,
        versions: [],
        work_id: title,
    };
}

function author(label: string, books: LibraryWork[]): LibraryGroup {
    return {
        book_pills: [],
        books,
        id: label,
        primary_kind: "author",
        primary_label: label,
        sort_name: label,
    };
}

const bible: LibraryGroup = {
    book_pills: [{ label: "Genesis", node_slug: "genesis", sort_order: 1 }],
    books: [work("King James Version", 1611)],
    id: "bible",
    primary_kind: "self",
    primary_label: "The Bible",
    sort_name: "Bible",
};

const library = [
    author("Georg Wilhelm Friedrich Hegel", [
        work("Phänomenologie des Geistes", 1807),
        work("Wissenschaft der Logik", 1832),
    ]),
    author("Charles Darwin", [work("On the Origin of Species", 1859)]),
    author("Plato", [work("Republic", -375)]),
    bible,
];

const titles = (filter: Partial<LibraryFilter>) =>
    filterLibrary(library, { ...NO_FILTER, ...filter }).flatMap((g) =>
        g.primary_kind === "self"
            ? [g.primary_label]
            : g.books.map((b) => b.title),
    );

describe("filterLibrary", () => {
    it("returns the library untouched when nothing is set", () => {
        expect(filterLibrary(library, NO_FILTER)).toBe(library);
    });

    it("matches an author's name to all their works", () => {
        expect(titles({ query: "hegel" })).toEqual([
            "Phänomenologie des Geistes",
            "Wissenschaft der Logik",
        ]);
    });

    it("ignores case and accents, and needs every word", () => {
        expect(titles({ query: "PHANOMENOLOGIE hegel" })).toEqual([
            "Phänomenologie des Geistes",
        ]);
        expect(titles({ query: "hegel origin" })).toEqual([]);
    });

    it("keeps a compilation whole when one of its books matches", () => {
        expect(titles({ query: "genesis" })).toEqual(["The Bible"]);
    });

    it("filters by genre", () => {
        expect(titles({ genres: new Set(["science", "scripture"]) })).toEqual([
            "On the Origin of Species",
            "The Bible",
        ]);
    });

    it("filters works by era, leaving out undated compilations", () => {
        expect(titles({ eras: new Set(["ancient", "lateModern"]) })).toEqual([
            "On the Origin of Species",
            "Republic",
        ]);
    });
});

describe("filterOptions", () => {
    it("offers only the genres and eras the library holds, in order", () => {
        const { genres, eras } = filterOptions(library);
        expect(eras).toEqual(["ancient", "modern", "lateModern"]);
        expect(genres).toContain("scripture");
        expect(genres).toContain("science");
    });
});
