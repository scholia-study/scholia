import { Link } from "@tanstack/react-router";
import type {
    ReferenceDirection,
    ReferencePassage,
    ReferencePassageEnd,
    ResourceType,
} from "../../../api/model";
import { useListReferencePassagesInfinite } from "../../../api/resources/resources";
import type { ExplorerNode } from "../graph";
import { KINDS } from "../kinds";

const PAGE_SIZE = 20;

interface PassageListProps {
    citing: ExplorerNode;
    cited: ExplorerNode;
    /** Shows every kind when absent. */
    kind?: ResourceType;
}

export function PassageList({ citing, cited, kind }: PassageListProps) {
    const query = useListReferencePassagesInfinite(
        {
            citing_work_id: citing.workId,
            citing_part: citing.partSlug,
            cited_work_id: cited.workId,
            cited_part: cited.partSlug,
            resource_type: kind,
            limit: PAGE_SIZE,
        },
        {
            query: {
                initialPageParam: 0,
                getNextPageParam: (lastPage, allPages) => {
                    const fetched = allPages.reduce(
                        (n, page) => n + (page.data?.passages.length ?? 0),
                        0,
                    );
                    const total = lastPage.data?.total ?? 0;
                    return fetched < total ? fetched : undefined;
                },
            },
        },
    );

    if (query.isPending) {
        return <p className="text-stone-500">Loading passages…</p>;
    }
    if (query.isError && !query.data) {
        return (
            <p className="text-stone-500">
                The passages could not be loaded.{" "}
                <button
                    type="button"
                    onClick={() => query.refetch()}
                    className="cursor-pointer underline hover:text-stone-900"
                >
                    Try again
                </button>
            </p>
        );
    }

    const passages = query.data.pages.flatMap(
        (page) => page.data?.passages ?? [],
    );
    return (
        <>
            <ol className="space-y-5">
                {passages.map((reference) => (
                    <PassageItem key={reference.id} reference={reference} />
                ))}
            </ol>
            {query.hasNextPage && (
                <button
                    type="button"
                    disabled={query.isFetchingNextPage}
                    onClick={() => query.fetchNextPage()}
                    className="mt-5 w-full cursor-pointer rounded border border-stone-300 py-1.5 text-xs text-stone-600 hover:text-stone-900 disabled:cursor-default disabled:opacity-50"
                >
                    {query.isFetchingNextPage ? "Loading…" : "Show more"}
                </button>
            )}
        </>
    );
}

function PassageItem({ reference }: { reference: ReferencePassage }) {
    const { citing, cited, source_location, editor_note } = reference;
    const kind = KINDS.find(({ type }) => type === reference.resource_type);
    return (
        <li
            className="space-y-2 border-l-2 pl-3"
            style={{ borderColor: kind?.color }}
        >
            <span className="sr-only">{kind?.label}</span>
            {citing && <PassageEnd end={citing} view="refers_to" />}
            {cited && <PassageEnd end={cited} view="referenced_by" />}
            {source_location && (
                <p className="text-xs text-stone-500">{source_location}</p>
            )}
            {editor_note && (
                <p className="text-xs text-stone-500">{editor_note}</p>
            )}
        </li>
    );
}

function PassageEnd({
    end: { locator, passage },
    view,
}: {
    end: ReferencePassageEnd;
    /** Which of the passage's references the reader opens on. */
    view: ReferenceDirection;
}) {
    return (
        <div lang={passage.language}>
            <Link
                to="/books/$bookSlug/$nodeSlug"
                params={{
                    bookSlug: passage.book_slug,
                    nodeSlug: passage.node_slug,
                }}
                search={{ s: sentenceKey(passage), r: "1", rv: view }}
                target="_blank"
                rel="noopener"
                className="text-xs text-stone-500 hover:text-stone-900 hover:underline"
            >
                {locator}
            </Link>
            <p className="line-clamp-4 leading-relaxed text-stone-800">
                {passage.excerpt}
            </p>
        </div>
    );
}

/** The reader can only select sentences of the body. */
function sentenceKey({
    sentence_kind,
    sentence_start_number: start,
    sentence_end_number: end,
}: ReferencePassageEnd["passage"]): string | undefined {
    if (sentence_kind !== "body") return undefined;
    return end == null ? String(start) : `${start}-${end}`;
}
