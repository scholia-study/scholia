import { createFileRoute } from "@tanstack/react-router";
import {
    getGetReferenceGraphSuspenseQueryOptions,
    useGetReferenceGraphSuspense,
} from "../api/resources/resources";
import { type ExplorerView, ReferenceExplorer } from "../modules/explorer";
import { SEO_COPY, seoHead } from "../modules/seo";

interface ReferencesSearch {
    /** Absent = galaxy, so the plain URL stays canonical. */
    view?: "lineage";
}

export const Route = createFileRoute("/references")({
    validateSearch: (search: Record<string, unknown>): ReferencesSearch => ({
        view: search.view === "lineage" ? "lineage" : undefined,
    }),
    loader: ({ context }) => {
        context.queryClient.prefetchQuery(
            getGetReferenceGraphSuspenseQueryOptions(),
        );
    },
    head: () =>
        seoHead({
            title: SEO_COPY.references.title,
            description: SEO_COPY.references.description,
            path: "/references",
        }),
    component: ReferencesPage,
});

function ReferencesPage() {
    const { data } = useGetReferenceGraphSuspense();
    const { view = "galaxy" } = Route.useSearch();
    const navigate = Route.useNavigate();
    const showView = (next: ExplorerView) =>
        navigate({
            search: { view: next === "lineage" ? next : undefined },
            replace: true,
        });
    return (
        <ReferenceExplorer
            data={data.data}
            view={view}
            onViewChange={showView}
        />
    );
}
