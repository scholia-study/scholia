// Turns a laid-out graph into vertex data: one star per work and one ribbon
// per link. Ribbons are widened in the shader so they always face the camera.

import { CubicBezierCurve3, Vector3 } from "three";
import { STAR_RAYS } from "../../genre";
import {
    type ExplorerGraph,
    type ExplorerLink,
    type ExplorerNode,
    nodeWeight,
} from "./graph";
import type { ExplorerLayout } from "./layout";
import { linkStrength } from "./strength";

const RIBBON_STEPS = 64;
const RIBBON_WIDTH = 0.0026;
/** External sources are drawn finer than the links between hosted texts. */
const SATELLITE_LINK_SHARE = 0.2;

/** What stars and ribbons have in common, one entry per vertex. */
interface Vertices {
    position: number[];
    /** Where the vertex goes when the tree flattens into a map. */
    mapPosition: number[];
    color: number[];
    alpha: number[];
    /** When in the growth animation the vertex appears; below 0, at once. */
    delay: number[];
    /** 1 for external sources and the links they make: hidden until lit. */
    satellite: number[];
    /** 1 while the vertex fades out as its node or link leaves the graph. */
    leave: number[];
    /** Id of the node or link each vertex belongs to. */
    owner: string[];
}

export interface Stars extends Vertices {
    radius: number[];
    rays: number[];
}

export interface Ribbons extends Vertices {
    tangent: number[];
    mapTangent: number[];
    /** -1 on one edge of the ribbon, 1 on the other. */
    side: number[];
    width: number[];
    /** Distance from the cited work, measured along the curve. */
    along: number[];
    index: number[];
}

type Rgb = [number, number, number];

function hexToRgb(hex: string): Rgb {
    const n = Number.parseInt(hex.slice(1), 16);
    return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}

/** From the centre of the star to the tips of its long rays. */
export function starRadius(node: ExplorerNode): number {
    if (node.external) {
        return 0.04 + Math.min(0.03, 0.003 * Math.sqrt(nodeWeight(node)));
    }
    const base = node.partSlug ? 0.07 : 0.16;
    return base + Math.min(0.36, 0.013 * Math.sqrt(nodeWeight(node)));
}

/**
 * From the cited work up to the citing one. Links between works on the crown
 * bow outwards, longer ones further, so neighbours do not run together.
 */
export function linkCurve(
    layout: ExplorerLayout,
    { citingId, citedId }: ExplorerLink,
): CubicBezierCurve3 {
    const at = (id: string) => new Vector3(...(layout.positions.get(id) ?? []));
    const from = at(citedId);
    const to = at(citingId);
    const rise = to.y - from.y;
    const across = new Vector3(to.x - from.x, 0, to.z - from.z);

    const fromRadius = Math.hypot(from.x, from.z);
    const toRadius = Math.hypot(to.x, to.z);
    const bothOnCrown =
        Math.min(fromRadius, toRadius) / (Math.max(fromRadius, toRadius) || 1);
    const bow = new Vector3(from.x + to.x, 0, from.z + to.z)
        .normalize()
        .multiplyScalar(0.35 * bothOnCrown * from.distanceTo(to));

    return new CubicBezierCurve3(
        from,
        from
            .clone()
            .addScaledVector(across, 0.3)
            .add(bow)
            .add(new Vector3(0, rise * 0.4, 0)),
        to
            .clone()
            .addScaledVector(across, -0.15)
            .add(bow)
            .add(new Vector3(0, -rise * 0.35, 0)),
        to,
    );
}

/** On the map every link bows to one side, away from the crowded centre. */
export function mapCurve(
    layout: ExplorerLayout,
    { citingId, citedId }: ExplorerLink,
): CubicBezierCurve3 {
    const at = (id: string) =>
        new Vector3(...(layout.mapPositions.get(id) ?? []));
    const from = at(citedId);
    const to = at(citingId);
    const across = to.clone().sub(from);
    const bow = new Vector3(-across.z, 0, across.x).multiplyScalar(0.2);
    if (bow.x * (from.x + to.x) + bow.z * (from.z + to.z) < -1e-6) bow.negate();
    return new CubicBezierCurve3(
        from,
        from.clone().addScaledVector(across, 0.33).add(bow),
        from.clone().addScaledVector(across, 0.67).add(bow),
        to,
    );
}

function growthDelay(
    owner: string,
    y: number,
    layout: ExplorerLayout,
    alreadyGrown: ReadonlySet<string>,
): number {
    if (alreadyGrown.has(owner)) return -1;
    return 0.85 * Math.min(1, Math.max(0, y / layout.height));
}

export function buildStars(
    graph: ExplorerGraph,
    layout: ExplorerLayout,
    alreadyGrown: ReadonlySet<string>,
): Stars {
    const stars: Stars = {
        position: [],
        mapPosition: [],
        color: [],
        alpha: [],
        delay: [],
        leave: [],
        satellite: [],
        owner: [],
        radius: [],
        rays: [],
    };
    for (const node of graph.nodes.values()) {
        const position = layout.positions.get(node.id);
        const mapPosition = layout.mapPositions.get(node.id);
        if (!position || !mapPosition) continue;
        stars.position.push(...position);
        stars.mapPosition.push(...mapPosition);
        stars.color.push(...hexToRgb(node.color));
        stars.alpha.push(nodeWeight(node) > 0 ? 1 : 0.45);
        stars.delay.push(
            growthDelay(node.id, position[1], layout, alreadyGrown),
        );
        stars.leave.push(0);
        stars.satellite.push(node.external ? 1 : 0);
        stars.owner.push(node.id);
        stars.radius.push(starRadius(node));
        stars.rays.push(STAR_RAYS[node.genre]);
    }
    return stars;
}

export function buildRibbons(
    graph: ExplorerGraph,
    layout: ExplorerLayout,
    alreadyGrown: ReadonlySet<string>,
): Ribbons {
    const ribbons: Ribbons = {
        position: [],
        mapPosition: [],
        color: [],
        alpha: [],
        delay: [],
        leave: [],
        satellite: [],
        owner: [],
        tangent: [],
        mapTangent: [],
        side: [],
        width: [],
        along: [],
        index: [],
    };
    // Strongest first, so thin lines are painted over thick ones.
    const links = [...graph.links.values()].sort((a, b) => b.total - a.total);
    for (const link of links) {
        const citing = graph.nodes.get(link.citingId);
        const cited = graph.nodes.get(link.citedId);
        if (!citing || !cited) continue;
        const curve = linkCurve(layout, link);
        const onMap = mapCurve(layout, link);
        const start = hexToRgb(cited.color);
        const end = hexToRgb(citing.color);
        const isSatelliteLink = citing.external || cited.external;
        const width =
            RIBBON_WIDTH *
            linkStrength(link.total) *
            (isSatelliteLink ? SATELLITE_LINK_SHARE : 1);
        const first = ribbons.owner.length;
        const along = curve.getLengths(RIBBON_STEPS);

        for (let i = 0; i <= RIBBON_STEPS; i++) {
            const t = i / RIBBON_STEPS;
            const point = curve.getPoint(t);
            const tangent = curve.getTangent(t);
            const mapPoint = onMap.getPoint(t);
            const mapTangent = onMap.getTangent(t);
            const delay = growthDelay(link.id, point.y, layout, alreadyGrown);
            for (const side of [-1, 1]) {
                ribbons.position.push(point.x, point.y, point.z);
                ribbons.mapPosition.push(...mapPoint.toArray());
                ribbons.tangent.push(tangent.x, tangent.y, tangent.z);
                ribbons.mapTangent.push(...mapTangent.toArray());
                ribbons.color.push(
                    start[0] + (end[0] - start[0]) * t,
                    start[1] + (end[1] - start[1]) * t,
                    start[2] + (end[2] - start[2]) * t,
                );
                ribbons.alpha.push(0.8);
                ribbons.delay.push(delay);
                ribbons.leave.push(0);
                ribbons.satellite.push(isSatelliteLink ? 1 : 0);
                ribbons.owner.push(link.id);
                ribbons.side.push(side);
                ribbons.width.push(width);
                ribbons.along.push(along[i]);
            }
            if (i < RIBBON_STEPS) {
                const a = first + i * 2;
                ribbons.index.push(a, a + 1, a + 2, a + 1, a + 3, a + 2);
            }
        }
    }
    return ribbons;
}
