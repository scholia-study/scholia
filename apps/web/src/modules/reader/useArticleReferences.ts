import { useListArticleReferencesInfinite } from "../../api/articles/articles";
import type { SentenceKind } from "../../api/model";

const ARTICLE_PAGE_SIZE = 20;

/** Published articles quoting a passage. The panel's count and the opened list
 *  share this query, so the list's first page is already there. */
export function useArticleReferences(
    bookSlug: string,
    range: { start: number; end: number; kind: SentenceKind } | null,
    enabled: boolean,
) {
    return useListArticleReferencesInfinite(
        bookSlug,
        {
            start: range?.start ?? 0,
            end: range?.end ?? 0,
            kind: range?.kind ?? "body",
            limit: ARTICLE_PAGE_SIZE,
        },
        {
            query: {
                enabled: !!range && enabled,
                initialPageParam: 0,
                getNextPageParam: (lastPage, allPages) => {
                    const fetched = allPages.reduce(
                        (n, page) => n + (page.data?.articles.length ?? 0),
                        0,
                    );
                    const total = lastPage.data?.total ?? 0;
                    return fetched < total ? fetched : undefined;
                },
            },
        },
    );
}
