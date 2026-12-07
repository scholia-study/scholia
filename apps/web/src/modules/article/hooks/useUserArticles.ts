import type { QueryClient } from "@tanstack/react-query";
import { useMemo } from "react";
import {
    getListUserArticlesQueryKey,
    type listUserArticlesResponseSuccess,
    useListUserArticles,
} from "#/api/articles/articles";
import type { ArticleDetailResponse } from "#/api/model";
import { useAuth } from "#/hooks/useAuth";

/**
 * The signed-in author's articles, plus which of them their plan lets
 * them edit: only the oldest `max_active` non-archived ones, unless the
 * plan is unlimited. Until the list loads everything counts as editable,
 * so an editor never flashes read-only.
 */
export function useUserArticles() {
    const { hasPermission } = useAuth();
    const hasUnlimitedArticles = hasPermission("articles_limit_1000");
    const { data, isLoading } = useListUserArticles({});
    const list = data?.data;

    const editableIds = useMemo(() => {
        if (hasUnlimitedArticles || !list) return null;
        return new Set(
            list.articles
                .filter((a) => a.status !== "archived")
                .sort(
                    (a, b) =>
                        new Date(a.created_at).getTime() -
                        new Date(b.created_at).getTime(),
                )
                .slice(0, list.limits.max_active)
                .map((a) => a.id),
        );
    }, [hasUnlimitedArticles, list]);

    return {
        articles: list?.articles ?? [],
        limits: list?.limits,
        isLoading,
        isEditable: (id: string) => editableIds === null || editableIds.has(id),
    };
}

/** Reflects a saved article in the cached list without refetching it. */
export function patchListedArticle(
    queryClient: QueryClient,
    saved: ArticleDetailResponse,
) {
    queryClient.setQueriesData<listUserArticlesResponseSuccess>(
        { queryKey: getListUserArticlesQueryKey() },
        (old) =>
            old && {
                ...old,
                data: {
                    ...old.data,
                    articles: old.data.articles.map((a) =>
                        a.id === saved.id
                            ? {
                                  ...a,
                                  title: saved.title,
                                  slug: saved.slug,
                                  description: saved.description,
                                  updated_at: saved.updated_at,
                              }
                            : a,
                    ),
                },
            },
    );
}
