import { createFileRoute, notFound } from "@tanstack/react-router";
import { FetchError } from "../api/fetcher";
import {
    getGetBlogSuspenseQueryOptions,
    useGetBlogSuspense,
} from "../api/series/series";
import { ArticleCard } from "../modules/article";
import { metaDescription, SEO_COPY, seoHead } from "../modules/seo";

const PER_PAGE = 20;

type BlogSearch = {
    page?: number;
};

export const Route = createFileRoute("/blogs/")({
    component: BlogPage,
    validateSearch: (search: Record<string, unknown>): BlogSearch => {
        const parsedPage = Number(search.page);
        // Absent = page 1, keeping the default out of the URL (same
        // reasoning as /articles: a clean canonical URL serves 200).
        return {
            page:
                !Number.isNaN(parsedPage) && parsedPage > 1
                    ? parsedPage
                    : undefined,
        };
    },
    loaderDeps: ({ search: { page } }) => ({ page }),
    loader: async ({ context, deps }) => {
        try {
            const res = await context.queryClient.ensureQueryData(
                getGetBlogSuspenseQueryOptions({
                    page: deps.page,
                    per_page: PER_PAGE,
                }),
            );
            const blog = res.data;
            return {
                name: blog.name,
                description: blog.description
                    ? metaDescription(blog.description)
                    : SEO_COPY.blog.description(blog.name),
            };
        } catch (err) {
            if (err instanceof FetchError && err.status === 404) {
                throw notFound();
            }
            throw err;
        }
    },
    head: ({ loaderData }) => {
        if (!loaderData) return {};
        return seoHead({
            title: SEO_COPY.blog.title(loaderData.name),
            description: loaderData.description,
            path: "/blogs",
        });
    },
});

function BlogPage() {
    const { page } = Route.useSearch();
    const navigate = Route.useNavigate();

    const { data } = useGetBlogSuspense({
        page,
        per_page: PER_PAGE,
    });
    const blog = data.data;
    const totalPages = Math.ceil(blog.total / PER_PAGE);

    return (
        <div className="w-full max-w-3xl mx-auto px-8 py-16">
            <h1 className="text-2xl font-bold text-stone-900 mb-2">
                {blog.name}
            </h1>
            {blog.description && (
                <p className="text-base text-stone-500 mb-2">
                    {blog.description}
                </p>
            )}
            <p className="text-xs text-stone-400 tabular-nums mb-8">
                {blog.total} {blog.total === 1 ? "post" : "posts"}
            </p>

            {blog.articles.length === 0 && (
                <p className="text-sm text-stone-400">No posts yet.</p>
            )}

            <div className="space-y-4">
                {blog.articles.map((article) => (
                    <ArticleCard
                        key={article.id}
                        article={article}
                        blogPost={true}
                    />
                ))}
            </div>

            {totalPages > 1 && (
                <div className="flex justify-center gap-2 mt-8">
                    {Array.from({ length: totalPages }, (_, i) => i + 1).map(
                        (p) => (
                            <button
                                key={p}
                                type="button"
                                onClick={() =>
                                    navigate({
                                        search: () => ({
                                            page: p > 1 ? p : undefined,
                                        }),
                                        startTransition: true,
                                    })
                                }
                                className={`px-3 py-1 text-sm rounded ${
                                    p === (page ?? 1)
                                        ? "bg-stone-800 text-white"
                                        : "text-stone-500 hover:bg-stone-100"
                                }`}
                            >
                                {p}
                            </button>
                        ),
                    )}
                </div>
            )}
        </div>
    );
}
