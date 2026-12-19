import { type QueryClient, useQueryClient } from "@tanstack/react-query";
import toast from "react-hot-toast";
import type { listResourcesResponseSuccess } from "../../api/resources/resources";
import {
    useRemoveUpvote,
    useUpvoteResource,
} from "../../api/resources/resources";

/**
 * Marking a reference helpful (ADR 0017). The cached lists are patched in
 * place rather than refetched, so the entry stays where the reader is
 * looking; the new order shows on the next fetch.
 */
export function useResourceUpvote() {
    const queryClient = useQueryClient();
    const onError = () => toast.error("Could not save that, try again");
    const upvote = useUpvoteResource({
        mutation: {
            onSuccess: (_, { id }) => markUpvoted(queryClient, id, true),
            onError,
        },
    });
    const remove = useRemoveUpvote({
        mutation: {
            onSuccess: (_, { id }) => markUpvoted(queryClient, id, false),
            onError,
        },
    });

    return {
        toggle: (id: string, upvoted: boolean) =>
            (upvoted ? remove : upvote).mutate({ id }),
        isPending: upvote.isPending || remove.isPending,
    };
}

function markUpvoted(queryClient: QueryClient, id: string, upvoted: boolean) {
    queryClient.setQueriesData<listResourcesResponseSuccess>(
        {
            predicate: (q) =>
                typeof q.queryKey[0] === "string" &&
                /^\/api\/books\/[^/]+\/resources$/.test(q.queryKey[0]),
        },
        (old) =>
            old && {
                ...old,
                data: {
                    resources: old.data.resources.map((r) =>
                        r.id === id ? { ...r, viewer_upvoted: upvoted } : r,
                    ),
                },
            },
    );
}
