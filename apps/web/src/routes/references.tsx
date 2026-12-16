import { createFileRoute } from "@tanstack/react-router";
import {
    getGetReferenceGraphSuspenseQueryOptions,
    useGetReferenceGraphSuspense,
} from "../api/resources/resources";
import { ReferenceExplorer } from "../modules/explorer";
import { SEO_COPY, seoHead } from "../modules/seo";

export const Route = createFileRoute("/references")({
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
    return <ReferenceExplorer data={data.data} />;
}
