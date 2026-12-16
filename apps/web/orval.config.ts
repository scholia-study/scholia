import { defineConfig } from "orval";

export default defineConfig({
    scholia: {
        input: {
            target: "../../openapi.json",
        },
        output: {
            mode: "tags-split",
            target: "src/api",
            schemas: "src/api/model",
            client: "react-query",
            override: {
                fetch: {
                    forceSuccessResponse: true,
                },
                mutator: {
                    path: "./src/api/fetcher.ts",
                    name: "customFetch",
                },
                query: {
                    useSuspenseQuery: true,
                },
                operations: {
                    get_node_page: {
                        query: {
                            useInfinite: true,
                            useSuspenseQuery: true,
                            useSuspenseInfiniteQuery: true,
                            useInfiniteQueryParam: "after",
                        },
                    },
                    list_reference_passages: {
                        query: {
                            useInfinite: true,
                            useInfiniteQueryParam: "offset",
                        },
                    },
                    list_article_references: {
                        query: {
                            useInfinite: true,
                            useInfiniteQueryParam: "offset",
                        },
                    },
                },
            },
        },
        hooks: {
            afterAllFilesWrite:
                "pnpm exec biome check --write --config-path=./biome.json ./src/api",
        },
    },
});
