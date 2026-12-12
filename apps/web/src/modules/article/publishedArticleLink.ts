/** Link props for a published article's public page: blog posts live
 * under `/blogs`, everything else under `/articles`. */
export function publishedArticleLink(article: {
    slug: string;
    blog_post: boolean;
}) {
    return article.blog_post
        ? ({ to: "/blogs/$slug", params: { slug: article.slug } } as const)
        : ({ to: "/articles/$slug", params: { slug: article.slug } } as const);
}

export function publishedArticlePath(article: {
    slug: string;
    blog_post: boolean;
}): string {
    return `${article.blog_post ? "/blogs" : "/articles"}/${article.slug}`;
}
