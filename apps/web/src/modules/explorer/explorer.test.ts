import { describe, expect, it } from "vitest";
import type { ReferenceGraphResponse } from "../../api/model";
import { type LibraryFilter, NO_FILTER } from "../library";
import {
    filterReferences,
    filterSources,
    referenceFilterOptions,
} from "./filter";
import { buildGraph, formatYear } from "./graph";
import { layoutGraph, yearHeights } from "./layout";
import { layoutLineage } from "./lineage";
import { type ShelfFilter, shelfEntries, shelfFilters } from "./shelf";

const data: ReferenceGraphResponse = {
    works: [
        {
            work_id: "bible",
            title: "The Bible",
            year_circa: false,
            book_slug: "kjv-bible",
            parts: [
                { slug: "genesis", label: "Genesis" },
                { slug: "job", label: "Job" },
            ],
        },
        {
            work_id: "republic",
            title: "Republic",
            author: "Plato",
            year: -375,
            year_circa: true,
            book_slug: "republic",
            parts: [],
        },
        {
            work_id: "milton",
            title: "Paradise Lost",
            author: "John Milton",
            year: 1674,
            year_circa: false,
            book_slug: "paradise-lost",
            parts: [],
        },
        {
            work_id: "commentary",
            title: "A Commentary",
            year: 1962,
            year_circa: false,
            parts: [],
        },
    ],
    edges: [
        {
            citing_work_id: "milton",
            cited_work_id: "bible",
            cited_part: "genesis",
            resource_type: "verbatim",
            count: 3,
        },
        {
            citing_work_id: "milton",
            cited_work_id: "bible",
            cited_part: "job",
            resource_type: "allusion",
            count: 2,
        },
        {
            citing_work_id: "commentary",
            cited_work_id: "milton",
            resource_type: "verbatim",
            count: 1,
        },
    ],
};

const collapsed = { expandedWorkIds: new Set<string>(), showExternal: true };
const expanded = { ...collapsed, expandedWorkIds: new Set(["bible"]) };

describe("buildGraph", () => {
    it("sums a compilation's parts while it is one work", () => {
        const { nodes, links } = buildGraph(data, collapsed);
        expect(links.get("milton>bible")).toMatchObject({
            total: 5,
            counts: { verbatim: 3, paraphrase: 0, allusion: 2 },
        });
        expect(nodes.get("bible")).toMatchObject({
            referencedBy: 5,
            expandable: true,
        });
    });

    it("splits the same references between the parts when expanded", () => {
        const { nodes, links } = buildGraph(data, expanded);
        expect(nodes.has("bible")).toBe(false);
        expect(links.get("milton>bible/genesis")?.total).toBe(3);
        expect(links.get("milton>bible/job")?.total).toBe(2);
        expect(nodes.get("milton")?.refersTo).toBe(5);
    });

    it("leaves out external works and their references on request", () => {
        const { nodes, links } = buildGraph(data, {
            ...collapsed,
            showExternal: false,
        });
        expect(nodes.has("commentary")).toBe(false);
        expect(links.has("commentary>milton")).toBe(false);
        expect(nodes.get("milton")?.referencedBy).toBe(0);
    });
});

describe("layoutGraph", () => {
    it("sets later works above earlier ones, the undated one at the foot", () => {
        const { positions } = layoutGraph(buildGraph(data, collapsed));
        const y = (id: string) => positions.get(id)?.[1] ?? Number.NaN;
        expect(y("bible")).toBeLessThan(y("republic"));
        expect(y("republic")).toBeLessThan(y("milton"));
        expect(y("milton")).toBeLessThan(y("commentary"));
    });

    it("turns height into distance from the centre on the map", () => {
        const { positions, mapPositions } = layoutGraph(
            buildGraph(data, collapsed),
        );
        const radius = (id: string) => {
            const [x, , z] = mapPositions.get(id) ?? [];
            return Math.hypot(x ?? Number.NaN, z ?? Number.NaN);
        };
        expect(radius("bible")).toBe(0);
        expect(radius("republic")).toBeLessThan(radius("milton"));
        expect(radius("milton")).toBeLessThan(radius("commentary"));

        const angle = ([x, , z]: number[] = []) => Math.atan2(z, x);
        expect(angle(mapPositions.get("milton"))).toBeCloseTo(
            angle(positions.get("milton")),
        );
    });

    it("keeps dated works in place when a compilation is expanded", () => {
        const before = layoutGraph(buildGraph(data, collapsed));
        const after = layoutGraph(buildGraph(data, expanded));
        expect(after.positions.get("milton")).toEqual(
            before.positions.get("milton"),
        );
        expect(after.positions.size).toBe(5);
    });
});

describe("yearHeights", () => {
    it("rises strictly with the year and compresses long gaps", () => {
        const heights = yearHeights([1790, -380, 1787, 1609]);
        const y = (year: number) => heights.get(year) ?? Number.NaN;
        expect(y(-380)).toBeLessThan(y(1609));
        expect(y(1787)).toBeLessThan(y(1790));
        expect(y(1609) - y(-380)).toBeLessThan(5 * (y(1790) - y(1787)));
    });

    it("places a single year without dividing by zero", () => {
        expect(yearHeights([1674]).get(1674)).toBeTypeOf("number");
    });
});

it("writes ancient years as circa BCE", () => {
    const republic = buildGraph(data, collapsed).nodes.get("republic");
    expect(republic && formatYear(republic)).toBe("c. 375 BCE");
});

describe("layoutLineage", () => {
    const layout = layoutLineage(buildGraph(data, collapsed));

    it("fills a large room and never shrinks for a small one", () => {
        const graph = buildGraph(data, collapsed);
        const room = {
            width: layout.width * 1.5,
            height: layout.height * 1.2,
        };
        const large = layoutLineage(graph, room);
        expect(large.width).toBeCloseTo(room.width);
        expect(large.height).toBeLessThanOrEqual(room.height);
        expect(large.height).toBeGreaterThan(room.height - 3);

        const small = layoutLineage(graph, { width: 100, height: 100 });
        expect(small.width).toBe(layout.width);
    });

    it("stands later works higher, on the undated one as ground", () => {
        const y = (id: string) => layout.boxes.get(id)?.y ?? Number.NaN;
        expect(y("milton")).toBeLessThan(y("republic"));
        expect(y("republic")).toBeLessThan(y("bible"));
    });

    it("opens a compilation into a row of its parts", () => {
        const opened = layoutLineage(
            buildGraph(data, {
                expandedWorkIds: new Set(["bible"]),
                showExternal: true,
            }),
        );
        const genesis = opened.boxes.get("bible/genesis");
        const job = opened.boxes.get("bible/job");
        expect(genesis && job && genesis.x + genesis.width < job.x).toBe(true);
        expect(genesis?.y).toBe(job?.y);
        expect(opened.paths.filter((p) => p.inFan)).toHaveLength(2);
        expect(opened.width).toBe(layout.width);
    });

    it("leaves external sources to the shelf", () => {
        expect(layout.boxes.has("commentary")).toBe(false);
        expect(layout.paths.map((p) => p.link.id)).toEqual(["milton>bible"]);
    });

    it("keeps every card clear of the others", () => {
        const works = Array.from({ length: 30 }, (_, i) => ({
            work_id: `w${i}`,
            title: `Work ${i}`,
            author: `Author ${i % 7}`,
            year: 1780 + ((i * 11) % 40),
            year_circa: false,
            book_slug: `w${i}`,
            parts: [],
        }));
        const edges = works.slice(1).map((work, i) => ({
            citing_work_id: work.work_id,
            cited_work_id: `w${Math.floor(i / 2)}`,
            resource_type: "allusion" as const,
            count: 1,
        }));
        const { boxes, paths } = layoutLineage(
            buildGraph({ works, edges }, collapsed),
        );
        const cards = [...boxes.values()];
        for (const [i, a] of cards.entries()) {
            for (const b of cards.slice(i + 1)) {
                const apart =
                    Math.abs(a.x - b.x) >= a.width ||
                    Math.abs(a.y - b.y) >= a.height;
                expect(apart).toBe(true);
            }
        }
        expect(paths.every((p) => !p.d.includes("NaN"))).toBe(true);
    });
});

describe("filterReferences", () => {
    const ids = (filter: Partial<LibraryFilter>) =>
        filterReferences(data, { ...NO_FILTER, ...filter }).works.map(
            (w) => w.work_id,
        );

    it("leaves everything in place when nothing is set", () => {
        expect(filterReferences(data, NO_FILTER)).toBe(data);
    });

    it("keeps the undated ground under the works that match", () => {
        const shown = ids({ query: "milton" });
        expect(shown).toContain("milton");
        expect(shown).toContain("bible");
        expect(shown).not.toContain("republic");
        expect(ids({ eras: new Set(["ancient"]) })).toContain("republic");
        expect(ids({ eras: new Set(["ancient"]) })).not.toContain("milton");
    });

    it("keeps a commentary only while it refers to a shown work", () => {
        for (const query of ["milton", "republic", "nothing at all"]) {
            const { works, edges } = filterReferences(data, {
                ...NO_FILTER,
                query,
            });
            for (const source of works.filter((w) => !w.book_slug)) {
                expect(
                    edges.some((e) => e.citing_work_id === source.work_id),
                ).toBe(true);
            }
        }
    });

    it("offers no choice for the ground, which always stays", () => {
        expect(referenceFilterOptions(data).genres).not.toContain("scripture");
    });
});

describe("the commentary shelf", () => {
    const source = (id: string, author: string, year: number) => ({
        work_id: id,
        title: id,
        author,
        year,
        year_circa: false,
        parts: [],
    });
    const cites = (from: string, to: string, count: number) => ({
        citing_work_id: from,
        cited_work_id: to,
        resource_type: "allusion" as const,
        count,
    });
    const shelved: ReferenceGraphResponse = {
        works: [
            ...data.works.filter((w) => w.book_slug),
            source("early", "Ann Lee", 1950),
            source("late", "Ann Lee", 2000),
            source("other", "Bo Ek", 1970),
        ],
        edges: [
            cites("early", "milton", 1),
            cites("late", "milton", 9),
            cites("other", "republic", 4),
        ],
    };
    const ids = (
        options: Partial<Parameters<typeof shelfEntries>[1]>,
        chosen: ShelfFilter[] = [],
    ) =>
        shelfEntries(buildGraph(filterSources(shelved, chosen), collapsed), {
            subjectId: null,
            ...options,
        }).map((e) => e.node.id);

    it("holds everything by date until a work is chosen", () => {
        expect(ids({})).toEqual(["early", "other", "late"]);
        expect(ids({ subjectId: "milton" })).toEqual(["late", "early"]);
    });

    it("narrows to chosen authors and works", () => {
        const options = shelfFilters(shelved.works);
        const lee = options.filter((o) => o.label === "Ann Lee");
        const other = options.filter((o) => o.value === "other");
        expect(lee).toMatchObject([{ type: "author", count: 2 }]);
        expect(ids({}, lee)).toEqual(["early", "late"]);
        expect(ids({}, [...lee, ...other])).toHaveLength(3);
        expect(ids({ subjectId: "milton" }, other)).toEqual([]);
    });

    it("keeps the selected source beside a work it never mentions", () => {
        expect(ids({ subjectId: "milton", selectedId: "other" })).toEqual([
            "late",
            "early",
            "other",
        ]);
    });
});
