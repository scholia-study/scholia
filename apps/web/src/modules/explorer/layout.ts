// Where everything stands. Height is time, oldest at the foot, and the works
// climb the axis in one spiral, so angle follows date too; a gap opens
// wherever the author changes, so an author's consecutive works lean together. Seen from above the tree flattens into a map, where distance
// from the centre takes over from height. Pure geometry, no three.js.

import { type ExplorerGraph, type ExplorerNode, nodeWeight } from "./graph";

export type Vec3 = [number, number, number];

const ROOT_Y = 0.25;
const COIL_HEIGHT = 1.4;
const FIRST_YEAR_Y = 0.4;
const LAST_YEAR_Y = 5.4;
const MAP_COIL_INNER = 0.3;
const MAP_COIL_OUTER = 1.8;
const MAP_FIRST_YEAR = 2.2;
const MAP_LAST_YEAR = 3.5;
const MAP_UNDATED = 3.8;
const MAP_EXTERNAL = 4.9;
const GROUND_RADIUS = 1.8;
const EXTERNAL_RADIUS = 3.1;
const COIL_TURNS = 3;
/** How far a satellite floats from the point it is pulled toward. */
const SATELLITE_ORBIT = 0.22;
const COIL_RADIUS = 0.8;
/** Empty space between two authors, as a share of one work's slot. */
const AUTHOR_GAP = 0.6;

/**
 * `label` names the band; `ring` marks the boundary where it begins, which is
 * what an era ring on the galaxy stands for.
 */
export const PERIODS = [
    { start: Number.NEGATIVE_INFINITY, label: "Antiquity", ring: "Antiquity" },
    { start: 500, label: "Middle Ages", ring: "Middle Ages" },
    { start: 1450, label: "1450–1800", ring: "1450–" },
    { start: 1800, label: "1800–1850", ring: "1800–" },
    { start: 1850, label: "1850–1900", ring: "1850–" },
    { start: 1900, label: "1900–1950", ring: "1900–" },
    { start: 1950, label: "1950–1990", ring: "1950–" },
    { start: 1990, label: "1990–2010", ring: "1990–" },
    { start: 2010, label: "Since 2010", ring: "2010–" },
];

export function periodIndexOf(year: number | null | undefined): number {
    const after = PERIODS.findIndex((p) => (year ?? 0) < p.start);
    return after === -1 ? PERIODS.length - 1 : Math.max(0, after - 1);
}

export interface EraMark {
    period: string;
    y: number;
    /** Where the era's ring runs on the map, just inside its first work. */
    mapRadius: number;
}

export interface ExplorerLayout {
    positions: Map<string, Vec3>;
    mapPositions: Map<string, Vec3>;
    eras: EraMark[];
    height: number;
}

/**
 * Heights in order of date. Two thousand empty years and the three between
 * two Critiques cannot share a linear scale, so each gap grows with the
 * logarithm of its length: order is exact, distance only suggestive.
 */
export function yearHeights(years: number[]): Map<number, number> {
    const sorted = [...new Set(years)].sort((a, b) => a - b);
    const raw: number[] = [];
    sorted.forEach((year, i) => {
        raw.push(
            i === 0
                ? 0
                : raw[i - 1] + 0.28 + 0.35 * Math.log10(year - sorted[i - 1]),
        );
    });
    const span = raw.at(-1) || 1;
    return new Map(
        sorted.map((year, i) => [
            year,
            FIRST_YEAR_Y + (raw[i] / span) * (LAST_YEAR_Y - FIRST_YEAR_Y),
        ]),
    );
}

/**
 * Heights for years the scale was not built from: external sources hang off
 * the scale of the works on Scholia, so showing them never moves the rest.
 */
/** Height of a boundary year that no work of the scale stands on. */
function heightInterpolator(
    heights: Map<number, number>,
): (year: number) => number {
    const known = [...heights].sort((a, b) => a[0] - b[0]);
    return (year) => {
        if (known.length === 0) return FIRST_YEAR_Y;
        const after = known.findIndex(([y]) => y >= year);
        if (after === 0) return known[0][1];
        if (after === -1) return known[known.length - 1][1];
        const [y0, h0] = known[after - 1];
        const [y1, h1] = known[after];
        return h0 + ((year - y0) / (y1 - y0)) * (h1 - h0);
    };
}

/** A stable number in [0, 1) for an id and a salt. */
function unitHash(id: string, salt: number): number {
    let hash = 2166136261 ^ salt;
    for (let i = 0; i < id.length; i++) {
        hash = Math.imul(hash ^ id.charCodeAt(i), 16777619);
    }
    return ((hash ^ (hash >>> 15)) >>> 0) / 2 ** 32;
}

function onCircle(angle: number, radius: number, y: number): Vec3 {
    return [Math.cos(angle) * radius, y, Math.sin(angle) * radius];
}

function crownRadius(y: number): number {
    return 1.35 + 0.85 * Math.sin((Math.PI * y) / LAST_YEAR_Y);
}

function mapRadius(y: number): number {
    const t = (y - FIRST_YEAR_Y) / (LAST_YEAR_Y - FIRST_YEAR_Y);
    return MAP_FIRST_YEAR + t * (MAP_LAST_YEAR - MAP_FIRST_YEAR);
}

/**
 * External sources circle the hosted works they refer to. A source pulled
 * toward several is drawn toward the one it cites most, squared so a clear
 * favourite wins and a real tie lands midway. Each keeps a fixed offset taken
 * from its id, so clusters never reshuffle when other sources come and go.
 */
function placeSatellites(
    graph: ExplorerGraph,
    positions: Map<string, Vec3>,
    mapPositions: Map<string, Vec3>,
    height: number,
) {
    const pulls = new Map<string, Map<string, number>>();
    for (const { citingId, citedId, total } of graph.links.values()) {
        for (const [satellite, host] of [
            [citingId, citedId],
            [citedId, citingId],
        ]) {
            if (!graph.nodes.get(satellite)?.external) continue;
            if (!positions.has(host) || graph.nodes.get(host)?.external) {
                continue;
            }
            const toHosts = pulls.get(satellite) ?? new Map<string, number>();
            toHosts.set(host, (toHosts.get(host) ?? 0) + total);
            pulls.set(satellite, toHosts);
        }
    }

    const closest = new Map<string, string>();
    const crowd = new Map<string, number>();
    for (const [satellite, toHosts] of pulls) {
        const [top] = [...toHosts].sort((a, b) => b[1] - a[1])[0];
        closest.set(satellite, top);
        crowd.set(top, (crowd.get(top) ?? 0) + 1);
    }

    let strays = 0;
    const unattached = [...graph.nodes.values()].filter(
        (n) => n.external && !pulls.has(n.id),
    );
    for (const node of graph.nodes.values()) {
        if (!node.external) continue;
        const toHosts = pulls.get(node.id);
        const top = closest.get(node.id);
        if (!toHosts || !top) {
            const angle = (strays++ / unattached.length) * 2 * Math.PI;
            positions.set(node.id, onCircle(angle, EXTERNAL_RADIUS, 0.1));
            mapPositions.set(
                node.id,
                onCircle(angle, MAP_EXTERNAL, height / 2),
            );
            continue;
        }
        const standing: Vec3 = [0, 0, 0];
        const flat: Vec3 = [0, 0, 0];
        let weight = 0;
        for (const [host, count] of toHosts) {
            const pull = count * count;
            weight += pull;
            for (let axis = 0; axis < 3; axis++) {
                standing[axis] += pull * (positions.get(host)?.[axis] ?? 0);
                flat[axis] += pull * (mapPositions.get(host)?.[axis] ?? 0);
            }
        }
        const orbit =
            SATELLITE_ORBIT * Math.sqrt(1 + (crowd.get(top) ?? 1) / 4);
        const reach = orbit * (0.6 + 0.4 * Math.cbrt(unitHash(node.id, 3)));
        const turn = 2 * Math.PI * unitHash(node.id, 1);
        const lift = 2 * unitHash(node.id, 2) - 1;
        const ring = Math.sqrt(1 - lift * lift);
        positions.set(node.id, [
            standing[0] / weight + Math.cos(turn) * ring * reach,
            standing[1] / weight + lift * reach,
            standing[2] / weight + Math.sin(turn) * ring * reach,
        ]);
        const turnOnMap = 2 * Math.PI * unitHash(node.id, 4);
        const reachOnMap =
            orbit * (0.6 + 0.4 * Math.sqrt(unitHash(node.id, 5)));
        mapPositions.set(node.id, [
            flat[0] / weight + Math.cos(turnOnMap) * reachOnMap,
            flat[1] / weight,
            flat[2] / weight + Math.sin(turnOnMap) * reachOnMap,
        ]);
    }
}

export function layoutGraph(graph: ExplorerGraph): ExplorerLayout {
    const height = LAST_YEAR_Y + 0.5;
    const positions = new Map<string, Vec3>();
    const mapPositions = new Map<string, Vec3>();
    const place = (
        id: string,
        angle: number,
        radius: number,
        y: number,
        radiusOnMap: number,
    ) => {
        positions.set(id, onCircle(angle, radius, y));
        mapPositions.set(id, onCircle(angle, radiusOnMap, height / 2));
    };
    const nodes = [...graph.nodes.values()];

    const authorOf = (node: ExplorerNode) => node.author ?? node.id;
    // Same-year works of one author stay side by side.
    const byYear = (a: ExplorerNode, b: ExplorerNode) =>
        (a.year ?? 0) - (b.year ?? 0) || authorOf(a).localeCompare(authorOf(b));
    const dated = nodes.filter((n) => n.year != null).sort(byYear);
    const crowned = dated.filter((n) => !n.external);
    const heights = yearHeights(crowned.map((n) => n.year ?? 0));
    const heightAt = heightInterpolator(heights);
    // Counted at i = 0 too: the last work and the first meet around the circle.
    const isNewAuthor = (node: ExplorerNode, i: number) =>
        authorOf(node) !== authorOf(crowned.at(i - 1) ?? node);
    const gaps = crowned.filter(isNewAuthor).length;
    const step = (2 * Math.PI) / (crowned.length + gaps * AUTHOR_GAP);
    let angle = 0;
    crowned.forEach((node, i) => {
        if (i > 0 && isNewAuthor(node, i)) angle += step * AUTHOR_GAP;
        const y = heights.get(node.year ?? 0) ?? 0;
        place(node.id, angle, crownRadius(y), y, mapRadius(y));
        angle += step;
    });

    const parts = nodes.filter((n) => n.partSlug && n.year == null);
    parts.forEach((node, i) => {
        const t = i / Math.max(1, parts.length - 1);
        place(
            node.id,
            t * COIL_TURNS * 2 * Math.PI,
            COIL_RADIUS,
            0.05 + t * COIL_HEIGHT,
            MAP_COIL_INNER + t * (MAP_COIL_OUTER - MAP_COIL_INNER),
        );
    });

    const undated = nodes
        .filter((n) => n.year == null && !n.partSlug && !n.external)
        .sort((a, b) => nodeWeight(b) - nodeWeight(a));
    // The undated work everything grows from stands on the axis.
    const root = parts.length === 0 && undated[0] ? undated[0] : null;
    if (root) place(root.id, 0, 0, ROOT_Y, 0);
    const grounded = undated.filter((n) => n !== root);
    grounded.forEach((node, i) => {
        place(
            node.id,
            (i / grounded.length) * 2 * Math.PI,
            GROUND_RADIUS,
            0.1,
            MAP_UNDATED,
        );
    });

    placeSatellites(graph, positions, mapPositions, height);

    const eras: EraMark[] = [];
    const occupied = new Set(crowned.map((n) => periodIndexOf(n.year)));
    for (const index of [...occupied].sort((a, b) => a - b)) {
        const { start, ring } = PERIODS[index];
        const y = index === 0 ? FIRST_YEAR_Y : heightAt(start);
        eras.push({
            period: ring,
            y,
            mapRadius:
                index === 0
                    ? (MAP_COIL_OUTER + mapRadius(y)) / 2
                    : mapRadius(y),
        });
    }

    return {
        positions,
        mapPositions,
        eras,
        height,
    };
}
