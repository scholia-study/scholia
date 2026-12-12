import { createFileRoute } from "@tanstack/react-router";
import {
    ArticlePageUI,
    loadPublishedArticle,
    PublishedArticle,
    publishedArticleHead,
} from "../modules/article";

export const Route = createFileRoute("/articles/$slug")({
    loader: ({ context, params }) =>
        loadPublishedArticle(context.queryClient, params.slug, false),
    head: ({ loaderData, params }) =>
        loaderData
            ? publishedArticleHead(loaderData, `/articles/${params.slug}`, {
                  name: "Articles",
                  path: "/articles",
              })
            : {},
    component: PublishedArticlePage,
    pendingComponent: () => <ArticlePageUI kind="loading" />,
    errorComponent: () => <ArticlePageUI kind="error" />,
    notFoundComponent: () => <ArticlePageUI kind="error" />,
});

function PublishedArticlePage() {
    const { slug } = Route.useParams();
    return <PublishedArticle slug={slug} />;
}
