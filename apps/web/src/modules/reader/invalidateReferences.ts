import type { QueryClient } from "@tanstack/react-query";

/**
 * A resource shows on every edition of its work, and a link on both works, so
 * refresh every resource list and every book's reference marks rather than
 * guess which.
 */
export function invalidateReferences(queryClient: QueryClient) {
    return queryClient.invalidateQueries({
        predicate: (q) =>
            typeof q.queryKey[0] === "string" &&
            /^\/api\/books\/[^/]+\/(resources|reference-marks)$/.test(
                q.queryKey[0],
            ),
    });
}
