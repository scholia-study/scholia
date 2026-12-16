// Where everything stands. Height is time, oldest at the foot; the circle
// around the axis is shared out between authors, so one author's works lean
// the same way. Seen from above the tree flattens into a map, where distance
// from the centre takes over from height. Pure geometry, no three.js.

import { type Era, eraOf } from "../../genre";
import { type ExplorerGraph, type ExplorerNode, nodeWeight } from "./graph";

export type Vec3 = [number, number, number];

const ROOT_Y = 0.25;
const COIL_HEIGHT = 1.4;
const FIRST_YEAR_Y = 0.4;
const LAST_YEAR_Y = 5.4;
const MAP_COIL_INNER = 0.25;
const MAP_COIL_OUTER = 0.95;
const MAP_FIRST_YEAR = 1.2;
const MAP_LAST_YEAR = 2.8;
const MAP_UNDATED = 3.1;
const COIL_TURNS = 3;
const COIL_RADIUS = 0.8;
/** Empty space between two authors, as a share of one work's slot. */
const AUTHOR_GAP = 0.6;

export interface EraMark {
    era: Era;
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

function byAuthor(nodes: ExplorerNode[]): ExplorerNode[][] {
    const groups = new Map<string, ExplorerNode[]>();
    for (const node of nodes) {
        const key = node.author ?? node.id;
        const group = groups.get(key);
        if (group) group.push(node);
        else groups.set(key, [node]);
    }
    return [...groups.values()];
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

    const dated = nodes
        .filter((n) => n.year != null)
        .sort((a, b) => (a.year ?? 0) - (b.year ?? 0));
    const heights = yearHeights(dated.map((n) => n.year ?? 0));
    const groups = byAuthor(dated);
    const step = (2 * Math.PI) / (dated.length + groups.length * AUTHOR_GAP);
    let angle = 0;
    for (const group of groups) {
        for (const node of group) {
            const y = heights.get(node.year ?? 0) ?? 0;
            place(node.id, angle, crownRadius(y), y, mapRadius(y));
            angle += step;
        }
        angle += step * AUTHOR_GAP;
    }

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
        .filter((n) => n.year == null && !n.partSlug)
        .sort(
            (a, b) =>
                Number(a.external) - Number(b.external) ||
                nodeWeight(b) - nodeWeight(a),
        );
    // The undated work everything grows from stands on the axis.
    const root =
        parts.length === 0 && undated[0] && !undated[0].external
            ? undated[0]
            : null;
    if (root) place(root.id, 0, 0, ROOT_Y, 0);
    const grounded = undated.filter((n) => n !== root);
    grounded.forEach((node, i) => {
        place(
            node.id,
            (i / grounded.length) * 2 * Math.PI,
            1.8,
            0.1,
            MAP_UNDATED,
        );
    });

    const eras: EraMark[] = [];
    let previousRadius = MAP_COIL_OUTER;
    for (const node of dated) {
        const era = eraOf(node.year);
        const y = heights.get(node.year ?? 0) ?? 0;
        const radius = mapRadius(y);
        if (eras.at(-1)?.era !== era) {
            eras.push({ era, y, mapRadius: (previousRadius + radius) / 2 });
        }
        previousRadius = radius;
    }

    return {
        positions,
        mapPositions,
        eras,
        height,
    };
}
