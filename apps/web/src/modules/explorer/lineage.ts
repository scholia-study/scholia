// The lineage chart: works as cards on a rising staircase, oldest at the foot,
// each later work a step up and to the right. Undated works (the Bible) are
// the ground the rest stands on. External sources are not placed here; they
// sit on their own shelf. Pure geometry in pixels, no DOM.

import type { ExplorerGraph, ExplorerLink, ExplorerNode } from "./graph";
import { PERIODS, periodIndexOf } from "./layout";
import { linkStrength } from "./strength";

const CARD_WIDTH = 144;
const CARD_HEIGHT = 46;
const GROUND_HEIGHT = 36;
/** A compilation opened up stands as a row of upright books. */
const PART_HEIGHT = 102;
const PART_GAP = 1;
const MARGIN_LEFT = 62;
const MARGIN_RIGHT = 4;
const MARGIN_TOP = 8;
/** Room between the ground and the first work, for its lines to show. */
const GROUND_CLEARANCE = 40;
/** How far each card stands out past the one below; its lines use this strip. */
const STEP_X = 34;
const STACK_GAP = 7;
/** Room for a bundle of curves between two authors who are closely linked. */
const BUNDLE_GAP = 50;
const BUNDLE_MIN_LINKS = 4;
const CORNER = 8;
/** Breathing room below the ground. */
const MARGIN_BOTTOM = 5;
const MAX_STRETCH = { x: 2, y: 1.5 };

export interface Box {
    x: number;
    y: number;
    width: number;
    height: number;
}

export interface LineagePath {
    link: ExplorerLink;
    d: string;
    width: number;
    /** The cited work is the later one, being dated by a revised edition. */
    againstTime: boolean;
    /** One of a whole fan of lines to the parts of a compilation. */
    inFan: boolean;
}

export interface Size {
    width: number;
    height: number;
}

/** How much larger than its smallest size the chart is drawn, each way. */
export interface Stretch {
    x: number;
    y: number;
}

export interface LineageLayout {
    stretch: Stretch;
    boxes: Map<string, Box>;
    paths: LineagePath[];
    eras: { label: string; y: number }[];
    width: number;
    height: number;
}

interface Placed {
    node: ExplorerNode;
    year: number;
    x: number;
    /** Distance of the card's foot from the top of the ground. */
    rise: number;
}

/** Each author's works together, authors in order of their first work. */
function authorRuns(nodes: ExplorerNode[]): ExplorerNode[][] {
    const runs = new Map<string, ExplorerNode[]>();
    for (const node of nodes) {
        const key = node.author ?? node.id;
        const run = runs.get(key);
        if (run) run.push(node);
        else runs.set(key, [node]);
    }
    return [...runs.values()];
}

function columnsOf(
    dated: ExplorerNode[],
    links: ExplorerLink[],
): Map<string, number> {
    const columns = new Map<string, number>();
    const datedIds = new Set(dated.map((n) => n.id));
    const related = new Set(
        links
            .filter((l) => datedIds.has(l.citingId) && datedIds.has(l.citedId))
            .flatMap((l) => [l.citingId, l.citedId]),
    );

    let x = MARGIN_LEFT;
    const apart = dated.filter((n) => !related.has(n.id));
    for (const node of apart) {
        columns.set(node.id, x);
        x += STEP_X;
    }
    if (apart.length > 0) x += CARD_WIDTH - STEP_X + 12;

    let previous: Set<string> | null = null;
    for (const run of authorRuns(dated.filter((n) => related.has(n.id)))) {
        const ids = new Set(run.map((n) => n.id));
        if (previous) {
            const before = previous;
            const shared = links.filter(
                (l) =>
                    (ids.has(l.citingId) && before.has(l.citedId)) ||
                    (ids.has(l.citedId) && before.has(l.citingId)),
            );
            x +=
                shared.length >= BUNDLE_MIN_LINKS
                    ? CARD_WIDTH - STEP_X + BUNDLE_GAP
                    : CORNER;
        }
        for (const node of run) {
            columns.set(node.id, x);
            x += STEP_X;
        }
        previous = ids;
    }
    return columns;
}

/** Later is never lower, and cards that share a column never touch. */
function placeCards(
    dated: ExplorerNode[],
    columns: Map<string, number>,
): Placed[] {
    const placed: Placed[] = [];
    for (const node of dated) {
        const x = columns.get(node.id) ?? MARGIN_LEFT;
        const year = node.year ?? 0;
        const last = placed.at(-1);
        let rise = GROUND_CLEARANCE;
        if (last) {
            const years = year - last.year;
            rise = last.rise + (years > 0 ? 14 + 5 * Math.log10(years) : 0);
        }
        for (const other of placed) {
            if (Math.abs(other.x - x) < CARD_WIDTH) {
                rise = Math.max(rise, other.rise + CARD_HEIGHT + STACK_GAP);
            }
        }
        placed.push({ node, year, x, rise });
    }
    return placed;
}

interface Route {
    link: ExplorerLink;
    older: Box;
    newer: Box;
    shape: "bracket" | "curve" | "loop";
    /** Width of the strip where a card stands out past the one above. */
    strip: number;
    /** Shares of the card edge, set once every route at a card is known. */
    exit: number;
    entry: number;
}

function shapeOf(older: Box, newer: Box, stretch: Stretch): Route["shape"] {
    if (newer.x <= older.x) return "loop";
    return newer.x - (older.x + older.width) < 48 * stretch.x
        ? "bracket"
        : "curve";
}

function spread(
    routes: Route[],
    end: "older" | "newer",
    set: (route: Route, share: number) => void,
) {
    const byCard = new Map<Box, Route[]>();
    for (const route of routes) {
        const group = byCard.get(route[end]);
        if (group) group.push(route);
        else byCard.set(route[end], [route]);
    }
    for (const group of byCard.values()) {
        group.forEach((route, i) => {
            set(route, (i + 1) / (group.length + 1));
        });
    }
}

/**
 * Orders the lines at each card so that they nest instead of crossing: the
 * bracket from the oldest work runs outermost, above nearer ones, while
 * curves arrive from below in the order their sources stand.
 */
function assignPorts(routes: Route[]) {
    const brackets = routes.filter((r) => r.shape === "bracket");
    const curves = routes.filter((r) => r.shape === "curve");
    spread(
        [...brackets].sort((a, b) => a.newer.y - b.newer.y),
        "older",
        (r, share) => {
            r.exit = share;
        },
    );
    spread(
        [...curves].sort((a, b) => a.newer.y - b.newer.y),
        "older",
        (r, share) => {
            r.exit = share;
        },
    );
    spread(
        [
            ...brackets.sort((a, b) => b.older.y - a.older.y),
            ...curves.sort((a, b) => a.older.y - b.older.y),
        ],
        "newer",
        (r, share) => {
            r.entry = share;
        },
    );
}

function pathOf({ older, newer, shape, strip, exit, entry }: Route): string {
    const endY = newer.y + newer.height * entry;
    if (shape === "bracket") {
        const x = older.x + 5 + (strip - 8) * exit;
        return `M${x} ${older.y}V${endY + CORNER}Q${x} ${endY} ${x + CORNER} ${endY}H${newer.x}`;
    }
    if (shape === "curve") {
        const x = older.x + older.width;
        const y = older.y + older.height * exit;
        const reach = Math.max(40, (newer.x - x) / 2);
        return `M${x} ${y}C${x + reach} ${y} ${newer.x - reach} ${endY} ${newer.x} ${endY}`;
    }
    const startX = older.x + older.width / 2;
    const endX = newer.x + newer.width / 2;
    const foot = newer.y + newer.height;
    const reach = (older.y - foot) / 2;
    return `M${startX} ${older.y}C${startX} ${older.y - reach} ${endX} ${foot + reach} ${endX} ${foot}`;
}

export function lineWidth(total: number): number {
    return Math.min(9, 0.7 + 0.42 * linkStrength(total));
}

/** Undated works one under the other, each whole or as a row of its parts. */
function layGround(
    ground: ExplorerNode[],
    left: number,
    right: number,
): { boxes: Map<string, Box>; depth: number } {
    const boxes = new Map<string, Box>();
    let depth = 0;
    for (const workId of new Set(ground.map((n) => n.workId))) {
        const row = ground.filter((n) => n.workId === workId);
        const isOpened = row[0].partSlug !== undefined;
        const height = isOpened ? PART_HEIGHT : GROUND_HEIGHT;
        const pitch = (right - left + PART_GAP) / row.length;
        row.forEach((node, i) => {
            boxes.set(node.id, {
                x: left + i * pitch,
                y: depth,
                width: pitch - PART_GAP,
                height,
            });
        });
        depth += height + STACK_GAP;
    }
    return { boxes, depth };
}

/** Fills the room on offer, but never shrinks: a small screen scrolls. */
function stretchTo(room: Size | null, smallest: Size): Stretch {
    const fit = (share: number, max: number) =>
        Math.min(max, Math.max(1, share));
    if (!room) return { x: 1, y: 1 };
    return {
        x: fit(room.width / smallest.width, MAX_STRETCH.x),
        y: fit(room.height / smallest.height, MAX_STRETCH.y),
    };
}

export function layoutLineage(
    graph: ExplorerGraph,
    room: Size | null = null,
): LineageLayout {
    const hosted = [...graph.nodes.values()].filter((n) => !n.external);
    const ground = hosted.filter((n) => n.year == null);
    const dated = hosted
        .filter((n) => n.year != null)
        .sort((a, b) => (a.year ?? 0) - (b.year ?? 0));
    const links = [...graph.links.values()];

    const placed = placeCards(dated, columnsOf(dated, links));
    const top = Math.max(0, ...placed.map((p) => p.rise + CARD_HEIGHT));
    const groundY = MARGIN_TOP + top;
    const right = Math.max(
        MARGIN_LEFT + 4 * CARD_WIDTH,
        ...placed.map((p) => p.x + CARD_WIDTH),
    );

    const laid = layGround(ground, MARGIN_LEFT, right);
    const smallest = {
        width: right + MARGIN_RIGHT,
        height: groundY + laid.depth + MARGIN_BOTTOM,
    };
    const stretch = stretchTo(room, smallest);
    const stretched = (box: Box): Box => ({
        x: box.x * stretch.x,
        y: box.y * stretch.y,
        width: box.width * stretch.x,
        height: box.height * stretch.y,
    });

    const boxes = new Map<string, Box>();
    for (const { node, x, rise } of placed) {
        boxes.set(
            node.id,
            stretched({
                x,
                y: groundY - rise - CARD_HEIGHT,
                width: CARD_WIDTH,
                height: CARD_HEIGHT,
            }),
        );
    }
    for (const [id, box] of laid.boxes) {
        boxes.set(id, stretched({ ...box, y: groundY + box.y }));
    }

    const paths: LineagePath[] = [];
    const routes: Route[] = [];
    for (const link of links) {
        const citing = boxes.get(link.citingId);
        const cited = boxes.get(link.citedId);
        if (!citing || !cited) continue;
        const isCitingGround = laid.boxes.has(link.citingId);
        const isCitedGround = laid.boxes.has(link.citedId);
        if (isCitingGround && isCitedGround) continue;
        if (isCitingGround || isCitedGround) {
            const [upper, lower] = isCitedGround
                ? [citing, cited]
                : [cited, citing];
            const part = graph.nodes.get(
                isCitedGround ? link.citedId : link.citingId,
            )?.partSlug;
            const x = upper.x + upper.width - 12;
            const foot = upper.y + upper.height;
            const partX = lower.x + lower.width / 2;
            const reach = (lower.y - foot) * 0.6;
            paths.push({
                link,
                d: part
                    ? `M${x} ${foot}C${x} ${foot + reach} ${partX} ${lower.y - reach} ${partX} ${lower.y}`
                    : `M${x} ${foot}V${lower.y}`,
                width: lineWidth(link.total),
                againstTime: false,
                inFan: part !== undefined,
            });
            continue;
        }
        const [older, newer] =
            citing.y > cited.y ? [citing, cited] : [cited, citing];
        routes.push({
            link,
            older,
            newer,
            shape: shapeOf(older, newer, stretch),
            strip: STEP_X * stretch.x,
            exit: 0.5,
            entry: 0.5,
        });
    }
    assignPorts(routes);
    for (const route of routes) {
        paths.push({
            link: route.link,
            d: pathOf(route),
            width: lineWidth(route.link.total),
            againstTime: route.older === boxes.get(route.link.citingId),
            inFan: false,
        });
    }

    const eras: LineageLayout["eras"] = [];
    let period = -1;
    for (const { year, rise } of placed) {
        const index = periodIndexOf(year);
        if (index === period) continue;
        period = index;
        eras.push({
            label: PERIODS[index].label,
            y: (groundY - rise + 4) * stretch.y,
        });
    }

    return {
        stretch,
        boxes,
        paths,
        eras,
        width: smallest.width * stretch.x,
        height: Math.floor(smallest.height * stretch.y),
    };
}

export interface Lineage {
    /** Steps to every work this one refers to, directly or through others. */
    ancestors: Map<string, number>;
    /** Steps to every work that refers to this one, likewise. */
    descendants: Map<string, number>;
}

export function lineageOf(graph: ExplorerGraph, id: string): Lineage {
    const cites = new Map<string, string[]>();
    const citedBy = new Map<string, string[]>();
    const add = (map: Map<string, string[]>, from: string, to: string) => {
        const targets = map.get(from);
        if (targets) targets.push(to);
        else map.set(from, [to]);
    };
    for (const { citingId, citedId } of graph.links.values()) {
        add(cites, citingId, citedId);
        add(citedBy, citedId, citingId);
    }
    return { ancestors: reach(cites, id), descendants: reach(citedBy, id) };
}

function reach(
    neighbours: Map<string, string[]>,
    start: string,
): Map<string, number> {
    const steps = new Map([[start, 0]]);
    for (const [id, distance] of steps) {
        for (const next of neighbours.get(id) ?? []) {
            if (!steps.has(next)) steps.set(next, distance + 1);
        }
    }
    return steps;
}
