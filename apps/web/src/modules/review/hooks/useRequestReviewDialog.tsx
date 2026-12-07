import { useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { useState } from "react";
import { getGetUserArticleQueryKey } from "#/api/articles/articles";
import type { ArticleDetailResponse } from "#/api/model";
import { SubmitReviewDialog } from "../components/SubmitReviewDialog";

/**
 * The author's entry point to editorial review. `canRequest` is false while
 * a request is pending or once the article is archived; the caller places
 * the trigger and renders `dialog`.
 */
export function useRequestReviewDialog(
    article: ArticleDetailResponse | undefined,
) {
    const [open, setOpen] = useState(false);
    const navigate = useNavigate();
    const queryClient = useQueryClient();

    const canRequest =
        !!article &&
        article.status !== "archived" &&
        !article.pending_review_request_id;

    const dialog =
        article && canRequest ? (
            <SubmitReviewDialog
                open={open}
                onClose={() => setOpen(false)}
                articleSlug={article.slug}
                articleStatus={article.status}
                onSubmitted={(requestId) => {
                    setOpen(false);
                    queryClient.invalidateQueries({
                        queryKey: getGetUserArticleQueryKey(article.slug),
                    });
                    navigate({
                        to: "/articles/review/$requestId",
                        params: { requestId },
                    });
                }}
            />
        ) : null;

    return { canRequest, open: () => setOpen(true), dialog };
}
