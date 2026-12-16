// @vitest-environment jsdom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { getListReferenceMarksQueryKey } from "../../api/resources/resources";
import { useKnownCounts } from "./context/ReferenceMarks";

const state = vi.hoisted(() => ({ showReferences: true }));
vi.mock("../../hooks/useAuth", () => ({
    useAuth: () => ({ isAuthenticated: true }),
}));
vi.mock("./context/ReaderPreferences", () => ({
    useReaderPreferences: () => state,
}));

function Panel({
    id,
    book,
    section,
    start,
    end = start,
}: {
    id: string;
    book: string;
    section?: string | null;
    start: number;
    end?: number;
}) {
    const counts = useKnownCounts(book, section, { start, end, kind: "body" });
    return <p data-testid={id}>{JSON.stringify(counts) ?? "unknown"}</p>;
}

const textOf = (id: string) => screen.getByTestId(id).textContent;

describe("useKnownCounts", () => {
    const fetchMock = vi.fn();
    let client: QueryClient;
    const load = (book: string, node: string | undefined, body: number[][]) =>
        client.setQueryData(
            getListReferenceMarksQueryKey(book, node ? { node } : undefined),
            { status: 200, data: { body, footnote: [] } },
        );

    beforeEach(() => {
        state.showReferences = true;
        vi.stubGlobal("fetch", fetchMock);
        fetchMock.mockReset();
        client = new QueryClient({
            defaultOptions: { queries: { staleTime: Infinity } },
        });
        load("kant", undefined, [[7, 7, 2, 1]]);
        load("kjv", "genesis", [[7, 7, 4, 0]]);
        load("kjv", "exodus", [[1600, 1600, 0, 3]]);
    });
    afterEach(() => {
        cleanup();
        vi.unstubAllGlobals();
    });

    it("keeps panels on different books, sections and sentences apart", () => {
        render(
            <QueryClientProvider client={client}>
                <Panel id="kant" book="kant" start={7} />
                <Panel id="genesis" book="kjv" section="genesis" start={7} />
                <Panel id="exodus" book="kjv" section="exodus" start={1600} />
                <Panel id="none" book="kjv" section="genesis" start={8} />
            </QueryClientProvider>,
        );
        expect(textOf("kant")).toBe('{"referenced_by":2,"refers_to":1}');
        expect(textOf("genesis")).toBe('{"referenced_by":4,"refers_to":0}');
        expect(textOf("exodus")).toBe('{"referenced_by":0,"refers_to":3}');
        expect(textOf("none")).toBe('{"referenced_by":0,"refers_to":0}');
        expect(fetchMock).not.toHaveBeenCalled();
    });

    it("doesn't guess for a range or an unknown section", () => {
        render(
            <QueryClientProvider client={client}>
                <Panel id="range" book="kant" start={7} end={8} />
                <Panel id="section" book="kjv" section={null} start={7} />
            </QueryClientProvider>,
        );
        expect(textOf("range")).toBe("unknown");
        expect(textOf("section")).toBe("unknown");
        expect(fetchMock).not.toHaveBeenCalled();
    });

    it("knows nothing while the underlines are off", () => {
        state.showReferences = false;
        render(
            <QueryClientProvider client={client}>
                <Panel id="off" book="kant" start={7} />
            </QueryClientProvider>,
        );
        expect(textOf("off")).toBe("unknown");
    });
});
