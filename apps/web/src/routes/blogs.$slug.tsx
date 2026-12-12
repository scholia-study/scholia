import { createFileRoute } from "@tanstack/react-router";
import {
    ArticlePageUI,
    loadPublishedArticle,
    PublishedArticle,
    publishedArticleHead,
} from "../modules/article";

export const Route = createFileRoute("/blogs/$slug")({
    loader: ({ context, params }) =>
        loadPublishedArticle(context.queryClient, params.slug, true),
    head: ({ loaderData, params }) =>
        loaderData
            ? publishedArticleHead(loaderData, `/blogs/${params.slug}`, {
                  name: "Blog",
                  path: "/blogs",
              })
            : {},
    component: BlogPostPage,
    pendingComponent: () => <ArticlePageUI kind="loading" />,
    errorComponent: () => <ArticlePageUI kind="error" />,
    notFoundComponent: () => <ArticlePageUI kind="error" />,
});

function BlogPostPage() {
    const { slug } = Route.useParams();
    return <PublishedArticle slug={slug} />;
}
