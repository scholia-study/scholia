import { Link } from "@tanstack/react-router";
import type {
    PassageArticleOrigin,
    PassageArticleResponse,
} from "../../../api/model";
import { publishedArticleLink } from "../../article";
import { kindAccent } from "../references";
import { LanguageChip, OtherEditionChip } from "./ReferenceChips";

/** Cross-edition origin chips, mirroring ReferenceEntry's badge model:
 *  prominent language chip when the article quotes another language's
 *  edition, subtle "other ed." when it quotes a same-language sibling.
 *  Nothing renders for articles quoting the current book directly. */
function OriginChips({
    origins,
    bookSlug,
    bookLanguage,
}: {
    origins: PassageArticleOrigin[];
    bookSlug: string;
    bookLanguage?: string;
}) {
    return (
        <>
            {origins
                .filter((o) => o.book_slug !== bookSlug)
                .map((o) =>
                    o.language !== bookLanguage ? (
                        <LanguageChip
                            key={o.book_slug}
                            language={o.language}
                            title={`Quotes the ${o.book_slug} edition`}
                        />
                    ) : (
                        <OtherEditionChip
                            key={o.book_slug}
                            title={`Quotes the ${o.book_slug} edition`}
                        />
                    ),
                )}
        </>
    );
}

/** A published article quoting the selected passage. */
export function ArticleReferenceEntry({
    article,
    bookSlug,
    bookLanguage,
}: {
    article: PassageArticleResponse;
    bookSlug: string;
    bookLanguage?: string;
}) {
    return (
        <Link
            {...publishedArticleLink(article)}
            target="_blank"
            rel="noopener"
            className="relative block rounded border border-l-[5px] border-stone-200 px-3 py-2 text-sm group hover:bg-stone-50"
            style={kindAccent("article")}
        >
            <div className="flex items-center gap-1.5">
                <span className="truncate text-stone-800 group-hover:underline">
                    {article.title}
                </span>
                <span className="sr-only">Article:</span>
                <OriginChips
                    origins={article.origins}
                    bookSlug={bookSlug}
                    bookLanguage={bookLanguage}
                />
            </div>
            <div className="mt-0.5 flex items-center gap-2 text-xs text-stone-400">
                <span>{article.author_display_name}</span>
                {article.published_at && (
                    <>
                        <span>&middot;</span>
                        <span>
                            {new Date(article.published_at).toLocaleDateString(
                                undefined,
                                {
                                    month: "long",
                                    day: "numeric",
                                    year: "numeric",
                                },
                            )}
                        </span>
                    </>
                )}
            </div>
        </Link>
    );
}
