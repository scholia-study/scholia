import { useMemo, useState } from "react";
import type { ReferenceGraphResponse } from "../../../api/model";
import { StarMark } from "../../../components/StarMark";
import { GENRE_RAMPS, SCRIPTURE_ACCENT, type WorkGenre } from "../../../genre";
import { buildGraph } from "../graph";
import { layoutGraph } from "../layout";
import type { Target } from "../scene";
import { ExplorerPanel } from "./ExplorerPanel";
import { ExplorerStage } from "./ExplorerStage";
import { LineageStage } from "./LineageStage";

export type ExplorerView = "galaxy" | "lineage";

const VIEWS: { value: ExplorerView; label: string }[] = [
    { value: "galaxy", label: "Galaxy" },
    { value: "lineage", label: "Lineage" },
];

const LEGEND: { genre: WorkGenre; label: string; color: string }[] = [
    { genre: "scripture", label: "Scripture", color: SCRIPTURE_ACCENT },
    {
        genre: "philosophy",
        label: "Philosophy",
        color: GENRE_RAMPS.philosophy.earlyModern,
    },
    {
        genre: "poetry",
        label: "Poetry",
        color: GENRE_RAMPS.poetry.earlyModern,
    },
    { genre: "drama", label: "Drama", color: GENRE_RAMPS.drama.earlyModern },
    {
        genre: "science",
        label: "Science",
        color: GENRE_RAMPS.science.earlyModern,
    },
    {
        genre: "mathematics",
        label: "Mathematics",
        color: GENRE_RAMPS.mathematics.earlyModern,
    },
];

export function ReferenceExplorer({
    data,
    view,
    onViewChange,
}: {
    data: ReferenceGraphResponse;
    view: ExplorerView;
    onViewChange: (view: ExplorerView) => void;
}) {
    const isLineage = view === "lineage";
    const [expandedWorkIds, setExpandedWorkIds] = useState<ReadonlySet<string>>(
        new Set(),
    );
    const [showExternal, setShowExternal] = useState(true);
    const [isMap, setIsMap] = useState(false);
    const [isFree, setIsFree] = useState(false);
    const [isSpinPaused, setIsSpinPaused] = useState(false);
    const [showLinks, setShowLinks] = useState(true);
    const [showIndirect, setShowIndirect] = useState(false);
    const [showCommentary, setShowCommentary] = useState(true);
    const [chosen, setSelection] = useState<Target | null>(null);

    const graph = useMemo(
        () =>
            buildGraph(data, {
                expandedWorkIds,
                showExternal: isLineage || showExternal,
            }),
        [data, isLineage, expandedWorkIds, showExternal],
    );
    // A source picked in the lineage may be hidden in the galaxy.
    const isPresent =
        chosen &&
        (chosen.type === "node" ? graph.nodes : graph.links).has(chosen.id);
    const selection = isPresent ? chosen : null;
    const layout = useMemo(() => layoutGraph(graph), [graph]);
    const legend = useMemo(() => {
        const present = new Set(
            [...graph.nodes.values()].map((node) => node.genre),
        );
        return LEGEND.filter(({ genre }) => present.has(genre));
    }, [graph]);

    const compilations = data.works.filter((work) => work.parts.length > 0);
    const hasExternal = data.works.some((work) => !work.book_slug);

    // Selected ids name nodes of the current graph, so they go stale with it.
    const toggleExpanded = (workId: string) => {
        setSelection(null);
        setExpandedWorkIds((current) => {
            const next = new Set(current);
            if (!next.delete(workId)) next.add(workId);
            return next;
        });
    };
    const openNode = (nodeId: string) => {
        const node = graph.nodes.get(nodeId);
        if (node?.expandable || node?.partSlug) toggleExpanded(node.workId);
    };

    const viewSwitch = (
        <fieldset className="mr-2 flex">
            <legend className="sr-only">View</legend>
            {VIEWS.map(({ value, label }) => (
                <button
                    key={value}
                    type="button"
                    aria-pressed={view === value}
                    onClick={() => onViewChange(value)}
                    className="cursor-pointer border border-stone-300 bg-white px-3 py-1 text-xs text-stone-600 first:rounded-l last:rounded-r last:border-l-0 hover:text-stone-900 aria-pressed:border-stone-800 aria-pressed:bg-stone-800 aria-pressed:text-white"
                >
                    {label}
                </button>
            ))}
        </fieldset>
    );

    const compilationToggles = compilations.map((work) => (
        <ToggleButton
            key={work.work_id}
            pressed={expandedWorkIds.has(work.work_id)}
            onClick={() => toggleExpanded(work.work_id)}
        >
            {work.title} by book
        </ToggleButton>
    ));

    return (
        <div className="flex flex-col bg-white lg:h-[calc(100dvh-3rem)] lg:flex-row">
            {isLineage ? (
                <div className="flex h-[85dvh] min-w-0 flex-1 flex-col lg:h-auto">
                    <LineageStage
                        controls={
                            <>
                                {viewSwitch}
                                <ToggleButton
                                    pressed={showIndirect}
                                    onClick={() =>
                                        setShowIndirect(!showIndirect)
                                    }
                                >
                                    Indirect lines
                                </ToggleButton>
                                {compilationToggles}
                                {hasExternal && (
                                    <ToggleButton
                                        pressed={showCommentary}
                                        onClick={() =>
                                            setShowCommentary(!showCommentary)
                                        }
                                    >
                                        Commentary
                                    </ToggleButton>
                                )}
                            </>
                        }
                        graph={graph}
                        selection={selection}
                        showIndirect={showIndirect}
                        showCommentary={hasExternal && showCommentary}
                        onSelect={setSelection}
                    />
                </div>
            ) : (
                <div className="relative h-[70dvh] min-w-0 flex-1 lg:h-auto">
                    <ExplorerStage
                        graph={graph}
                        layout={layout}
                        selection={selection}
                        isMap={isMap}
                        isFree={isFree}
                        isSpinPaused={isSpinPaused}
                        showLinks={showLinks}
                        onMapChange={setIsMap}
                        onSelect={setSelection}
                        onOpen={openNode}
                        onOpenLineage={() => onViewChange("lineage")}
                    />
                    <div className="absolute top-4 left-4 flex flex-wrap gap-2">
                        {viewSwitch}
                        <ToggleButton
                            pressed={isMap}
                            onClick={() => setIsMap(!isMap)}
                        >
                            Flat map
                        </ToggleButton>
                        <ToggleButton
                            pressed={isFree}
                            onClick={() => setIsFree(!isFree)}
                        >
                            Free camera
                        </ToggleButton>
                        <ToggleButton
                            pressed={isSpinPaused}
                            onClick={() => setIsSpinPaused(!isSpinPaused)}
                        >
                            Pause rotation
                        </ToggleButton>
                        {compilationToggles}
                        <ToggleButton
                            pressed={showLinks}
                            onClick={() => setShowLinks(!showLinks)}
                        >
                            Links
                        </ToggleButton>
                        {hasExternal && (
                            <ToggleButton
                                pressed={showExternal}
                                onClick={() => {
                                    setSelection(null);
                                    setShowExternal(!showExternal);
                                }}
                            >
                                External sources
                            </ToggleButton>
                        )}
                    </div>
                    <div className="pointer-events-none absolute right-4 bottom-4 left-4 flex flex-wrap justify-between gap-x-6 gap-y-1 text-xs text-stone-500">
                        <ul className="flex flex-wrap gap-x-4">
                            {legend.map(({ genre, label, color }) => (
                                <li
                                    key={label}
                                    className="flex items-center gap-1.5"
                                >
                                    <StarMark
                                        genre={genre}
                                        color={color}
                                        className="size-3.5 dark:brightness-[2.2]"
                                    />
                                    {label}
                                </li>
                            ))}
                        </ul>
                        <p>
                            {isMap
                                ? "Oldest at the centre. Drag up to raise the tree"
                                : isFree
                                  ? "Drag to turn, right-drag to move, scroll to zoom. Click a star to fly to it"
                                  : "Drag to turn, scroll to zoom. Look from above for a map"}
                        </p>
                    </div>
                </div>
            )}
            <aside className="border-t border-stone-200 lg:w-96 lg:shrink-0 lg:overflow-y-auto lg:border-t-0 lg:border-l">
                <ExplorerPanel
                    graph={graph}
                    selection={selection}
                    onSelect={setSelection}
                />
            </aside>
        </div>
    );
}

function ToggleButton({
    pressed,
    onClick,
    children,
}: {
    pressed: boolean;
    onClick: () => void;
    children: React.ReactNode;
}) {
    return (
        <button
            type="button"
            aria-pressed={pressed}
            onClick={onClick}
            className="cursor-pointer rounded border border-stone-300 bg-white px-3 py-1 text-xs text-stone-600 hover:text-stone-900 aria-pressed:border-stone-800 aria-pressed:bg-stone-800 aria-pressed:text-white"
        >
            {children}
        </button>
    );
}
