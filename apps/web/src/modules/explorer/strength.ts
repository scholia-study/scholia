/** Counts run from 1 to several hundred, so strength follows the root. */
export function linkStrength(total: number): number {
    return Math.sqrt(total);
}
