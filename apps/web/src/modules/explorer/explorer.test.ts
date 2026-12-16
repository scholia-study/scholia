import { describe, expect, it } from "vitest";
import type { ReferenceGraphResponse } from "../../api/model";
import { buildGraph, formatYear } from "./graph";
import { layoutGraph, yearHeights } from "./layout";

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
