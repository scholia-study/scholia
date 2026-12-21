import type { CSSProperties } from "react";
import type { ReferenceDirection, ResourceType } from "../../api/model";

/** What a reference list entry is: a resource's closeness, or an article. */
export type ReferenceKind = ResourceType | "article";

/** Where the other end of a reference lives. */
export type ReferenceOrigin = "all" | "scholia" | "external";

export const REFERENCE_KINDS: Record<ReferenceDirection, ReferenceKind[]> = {
    referenced_by: ["verbatim", "paraphrase", "allusion", "article"],
    refers_to: ["verbatim", "paraphrase", "allusion"],
};

export const KIND_LABELS: Record<ReferenceKind, string> = {
    verbatim: "Verbatim",
    paraphrase: "Paraphrase",
    allusion: "Allusion",
    article: "Article",
};

export const KIND_COLORS: Record<ReferenceKind, string> = {
    verbatim: "var(--color-kind-verbatim)",
    paraphrase: "var(--color-kind-paraphrase)",
    allusion: "var(--color-kind-allusion)",
    article: "var(--color-kind-article)",
};

/** A reference card's left rule and faint wash, both in its kind's colour. */
export function kindAccent(kind: ReferenceKind): CSSProperties {
    const color = KIND_COLORS[kind];
    return {
        borderLeftColor: color,
        backgroundColor: `color-mix(in srgb, ${color} 6%, transparent)`,
    };
}

export const DIRECTION_LABELS: Record<ReferenceDirection, string> = {
    referenced_by: "Referenced by",
    refers_to: "Refers to",
};

export const DIRECTION_COLORS: Record<ReferenceDirection, string> = {
    referenced_by: "var(--color-referenced-by)",
    refers_to: "var(--color-refers-to)",
};

export function isReferenceDirection(
    view: string | undefined,
): view is ReferenceDirection {
    return view === "referenced_by" || view === "refers_to";
}

const LEGACY_VIEWS: Record<string, ReferenceKind> = {
    verbatim: "verbatim",
    paraphrase: "paraphrase",
    allusion: "allusion",
    articles: "article",
};

/**
 * The panel view a stored `rv` value opens, with the kind filter it implies.
 * The per-closeness and articles views predate the direction split; their
 * links all meant "things referencing this passage", so they open Referenced
 * by filtered to that kind.
 */
export function resolveResourceView(view: string | undefined): {
    view: string | undefined;
    kinds?: ReferenceKind[];
} {
    const legacy = view ? LEGACY_VIEWS[view] : undefined;
    return legacy ? { view: "referenced_by", kinds: [legacy] } : { view };
}
