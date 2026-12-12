import { createFileRoute, notFound } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { getMeQueryOptions } from "../api/auth/auth";
import type {
    ArticleResponse,
    CollegiumResponse,
    EditorialLabelResponse,
    TopicResponse,
} from "../api/model";
import { LaurelRule } from "../components/LaurelRule";
import {
    ArticleCard,
    EditorialLabelChips,
    TopicTags,
} from "../modules/article";
import { CollegiumCard, CollegiumSeal } from "../modules/collegium";
import { MemberChips } from "../modules/user";

export const Route = createFileRoute("/_auth/_manage/manage/ui-kit/")({
    beforeLoad: async ({ context }) => {
        const me = await context.queryClient.fetchQuery(getMeQueryOptions());
        if (!me?.data?.permissions?.includes("admin_panel")) {
            throw notFound();
        }
    },
    component: UiKit,
});

const label = (slug: string, name: string): EditorialLabelResponse => ({
    id: slug,
    slug,
    name,
    revokes_on_edit: false,
});

/** The seeded labels plus one unknown slug, to show the fallback tone. */
const LABELS = [
    label("featured", "Featured"),
    label("high-quality", "High Quality"),
    label("imprimatur", "Imprimatur"),
    label("ui-kit-unlisted", "Unlisted label"),
];

const TOPICS: TopicResponse[] = [
    { id: "t1", slug: "german-idealism", name: "German Idealism" },
    { id: "t2", slug: "metaphysics", name: "Metaphysics" },
];

const MEMBER_ROLES = [
    "scholiast",
    "scholiast_benefactor",
    "scholiast_patron",
    "editor",
];

const SAMPLE_ARTICLE: ArticleResponse = {
    id: "ui-kit-sample",
    slug: "ui-kit-sample",
    title: "On the Architectonic of Pure Reason",
    description: "A sample card with every optional part filled in.",
    author_display_name: "Sample Author",
    author_user_id: "ui-kit-sample",
    author_public_roles: [],
    status: "published",
    labels: [LABELS[0]],
    topics: TOPICS,
    created_at: "2026-01-01T00:00:00Z",
    updated_at: "2026-01-01T00:00:00Z",
    published_at: "2026-01-01T00:00:00Z",
};

const BARE_ARTICLE: ArticleResponse = {
    ...SAMPLE_ARTICLE,
    id: "ui-kit-bare",
    title: "A card with no labels, description or topics",
    description: null,
    labels: [],
    topics: [],
};

const SAMPLE_COLLEGIUM: CollegiumResponse = {
    id: "ui-kit-collegium",
    slug: "ui-kit-collegium",
    name: "The Königsberg Circle",
    description: "A sample collegium you steward.",
    is_private: true,
    member_count: 7,
    my_pending_request: false,
    my_role: "steward",
    review_visibility: "members",
    created_at: "2026-01-01T00:00:00Z",
};

const PENDING_COLLEGIUM: CollegiumResponse = {
    ...SAMPLE_COLLEGIUM,
    id: "ui-kit-pending",
    name: "Lyceum",
    description: "A collegium you have asked to join.",
    is_private: false,
    member_count: 1,
    my_pending_request: true,
    my_role: null,
};

function UiKit() {
    return (
        <div className="w-full max-w-4xl mx-auto px-8 py-12">
            <h1 className="text-2xl font-bold text-stone-900 mb-1">UI kit</h1>
            <p className="text-sm text-stone-500 mb-10">
                Every variant on sample data, in the current theme and in a
                forced-dark panel. Nothing here is saved or linked to real
                records.
            </p>

            <Section title="Editorial labels" note="On cards and articles">
                <EditorialLabelChips labels={LABELS} clickable={false} />
            </Section>

            <Section title="Member tiers" note="On public profiles">
                <div className="flex flex-col items-start gap-2">
                    {MEMBER_ROLES.map((role) => (
                        <MemberChips key={role} roles={[role]} />
                    ))}
                </div>
            </Section>

            <Section title="Topic tags" note="On the article page">
                <TopicTags topics={TOPICS} />
            </Section>

            <Section
                title="Article cards"
                note="Listings, series, profiles"
                stacked
            >
                <div className="space-y-4">
                    <ArticleCard article={SAMPLE_ARTICLE} />
                    <ArticleCard article={BARE_ARTICLE} />
                </div>
            </Section>

            <Section
                title="Collegium cards"
                note="My collegia, Discover"
                stacked
            >
                <div className="space-y-4">
                    <CollegiumCard collegium={SAMPLE_COLLEGIUM} />
                    <CollegiumCard
                        collegium={PENDING_COLLEGIUM}
                        onJoinRequested={() => {}}
                    />
                </div>
            </Section>

            <Section title="Collegium page" note="Seal and laurel rule">
                <div className="flex items-center gap-4 mb-5">
                    <CollegiumSeal name="The Königsberg Circle" large />
                    <CollegiumSeal name="Lyceum" />
                </div>
                <LaurelRule />
            </Section>
        </div>
    );
}

function Section({
    title,
    note,
    stacked,
    children,
}: {
    title: string;
    note: string;
    /** One panel per row, for components that need the full width. */
    stacked?: boolean;
    children: ReactNode;
}) {
    return (
        <section className="mb-12">
            <div className="flex items-baseline gap-3 mb-3">
                <h2 className="text-lg font-semibold text-stone-900">
                    {title}
                </h2>
                <span className="text-xs text-stone-400">{note}</span>
            </div>
            <div className={`grid gap-4 ${stacked ? "" : "md:grid-cols-2"}`}>
                <Panel caption="Current theme">{children}</Panel>
                <Panel caption="Dark" dark>
                    {children}
                </Panel>
            </div>
        </section>
    );
}

function Panel({
    caption,
    dark,
    children,
}: {
    caption: string;
    dark?: boolean;
    children: ReactNode;
}) {
    return (
        <div
            data-theme={dark ? "dark" : undefined}
            className="border border-stone-200 bg-stone-50 p-5 text-stone-900"
        >
            <div className="mb-3 text-xs uppercase tracking-wider text-stone-400">
                {caption}
            </div>
            {children}
        </div>
    );
}
