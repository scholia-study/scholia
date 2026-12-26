import type { PageMarkerResponse } from "../../api/model";

const BEKKER_LINE = /^\d+[ab](\d+)$/;

function isEveryNth(line: number, interval: number): boolean {
    return line === 1 || line % interval === 0;
}

/**
 * Whether a marker stays out of the margin.
 *
 * Verse lines are thinned to every Nth line via the reader display pref: line
 * 1 always shows, then multiples of the interval. Bekker lines are always
 * thinned to column openings and every fifth line, as they are printed; the
 * ones in between exist so that citations can be exact. Other systems (verse,
 * page) and non-numeric refs are never thinned.
 */
export function lineMarkerHidden(
    pm: Pick<PageMarkerResponse, "system_slug" | "ref_value">,
    interval: number,
): boolean {
    if (pm.system_slug === "bekker") {
        const line = BEKKER_LINE.exec(pm.ref_value)?.[1];
        return line !== undefined && !isEveryNth(Number(line), 5);
    }
    if (pm.system_slug !== "line") return false;
    const n = Number.parseInt(pm.ref_value, 10);
    return Number.isFinite(n) && !isEveryNth(n, interval);
}
