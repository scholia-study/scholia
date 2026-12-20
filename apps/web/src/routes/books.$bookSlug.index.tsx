import WestOutlined from "@mui/icons-material/WestOutlined";
import {
    createFileRoute,
    Link,
    notFound,
    useLocation,
} from "@tanstack/react-router";
import {
    getGetBookSuspenseQueryOptions,
    useGetBookSuspense,
} from "../api/books/books";
import { FetchError } from "../api/fetcher";
import {
    getGetTocSuspenseQueryOptions,
    useGetTocSuspense,
} from "../api/toc/toc";
import { BibleShapeFullToc, BookContents, Headpiece } from "../modules/reader";
import {
    bookJsonLd,
    breadcrumbJsonLd,
    metaDescription,
    SEO_COPY,
    seoHead,
    toBookMeta,
} from "../modules/seo";

export const Route = createFileRoute("/books/$bookSlug/")({
    loader: async ({ context, params }) => {
        context.queryClient.prefetchQuery(
            getGetTocSuspenseQueryOptions(params.bookSlug),
        );
        try {
            const bookRes = await context.queryClient.ensureQueryData(
                getGetBookSuspenseQueryOptions(params.bookSlug),
            );
            return { bookMeta: toBookMeta(bookRes.data) };
        } catch (err) {
            if (err instanceof FetchError && err.status === 404) {
                throw notFound();
            }
            throw err;
        }
    },
    head: ({ loaderData, params }) => {
        if (!loaderData) return {};
        const { bookMeta } = loaderData;
        const path = `/books/${params.bookSlug}`;
        return seoHead({
            title: SEO_COPY.bookToc.title(bookMeta.title),
            description: metaDescription(
                SEO_COPY.bookToc.description(
                    bookMeta.title,
                    bookMeta.publicationYear,
                    bookMeta.author,
                ),
            ),
            path,
            ogType: "book",
            jsonLd: [
                bookJsonLd(bookMeta, path),
                breadcrumbJsonLd([
                    { name: "Library", path: "/" },
                    { name: bookMeta.title, path },
                ]),
            ],
        });
    },
    component: BookPage,
});

function BookPage() {
    const { bookSlug } = Route.useParams();
    const { data: bookData } = useGetBookSuspense(bookSlug);
    const { data: tocData, isLoading, error } = useGetTocSuspense(bookSlug);
    const book = bookData.data;
    const toc = tocData.data;
    // URL fragment shortcut, e.g. /books/kjv-bible#john — used by the
    // library book pills to jump straight to a Bible-book section on
    // this TOC page.
    const { hash } = useLocation();
    const initialAnchor = hash ? hash.replace(/^#/, "") : undefined;

    // Same Bible-shape detection as the sidebar PanelToc — top-level
    // nodes are bibliographic anchors (Genesis, John) with chapter
    // children to pick. Essay collections (Peirce) anchor sources on
    // leaf nodes and keep the default TOC.
    const isBibleShape =
        !!toc &&
        toc.length > 0 &&
        toc.every((n) => n.source_id && n.children.length > 0);

    return (
        <div className="flex h-full bg-stone-50">
            <div className="max-w-3xl mx-auto px-8 py-16 w-full">
                <Link
                    to="/"
                    className="group mb-4 inline-flex items-center gap-1.5 text-sm text-stone-500 transition-colors hover:text-stone-900"
                >
                    <WestOutlined
                        sx={{ fontSize: 16 }}
                        className="transition-transform group-hover:-translate-x-0.5"
                    />
                    Library
                </Link>
                <header className="mt-6 mb-14 text-center">
                    <div className="mb-6">
                        <Headpiece />
                    </div>
                    {book.author && (
                        <p className="mb-4 text-xs tracking-[0.3em] text-stone-500 uppercase">
                            {book.author}
                        </p>
                    )}
                    <h1 className="text-4xl font-bold text-balance text-stone-900">
                        {book.title}
                    </h1>
                    {book.publication_year != null && (
                        <p className="mt-4 text-sm text-stone-500 italic">
                            {formatYear(book.publication_year)}
                        </p>
                    )}
                </header>
                {isLoading && <p className="text-stone-400">Loading...</p>}
                {error ? (
                    <p className="text-red-500">
                        Failed to load table of contents.
                    </p>
                ) : null}
                {toc && isBibleShape ? (
                    <BibleShapeFullToc
                        toc={toc}
                        bookSlug={bookSlug}
                        initialAnchor={initialAnchor}
                    />
                ) : toc ? (
                    <BookContents toc={toc} bookSlug={bookSlug} />
                ) : null}
            </div>
        </div>
    );
}

function formatYear(year: number): string {
    return year < 0 ? `${-year} BCE` : String(year);
}
