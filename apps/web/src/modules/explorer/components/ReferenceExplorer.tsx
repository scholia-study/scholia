import { useMemo, useState } from "react";
import type { ReferenceGraphResponse } from "../../../api/model";
import { GENRE_RAMPS, SCRIPTURE_ACCENT, type WorkGenre } from "../../../genre";
import { buildGraph } from "../graph";
import { layoutGraph } from "../layout";
import { STAR_RAYS } from "../rays";
import type { Target } from "../scene";
import { ExplorerPanel } from "./ExplorerPanel";
import { ExplorerStage } from "./ExplorerStage";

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
];

export function ReferenceExplorer({ data }: { data: ReferenceGraphResponse }) {
    const [expandedWorkIds, setExpandedWorkIds] = useState<ReadonlySet<string>>(
        new Set(),
    );
    const [showExternal, setShowExternal] = useState(true);
    const [isMap, setIsMap] = useState(false);
    const [isFree, setIsFree] = useState(false);
    const [isSpinPaused, setIsSpinPaused] = useState(false);
    const [showLinks, setShowLinks] = useState(true);
    const [selection, setSelection] = useState<Target | null>(null);

    const graph = useMemo(
        () => buildGraph(data, { expandedWorkIds, showExternal }),
        [data, expandedWorkIds, showExternal],
    );
    const layout = useMemo(() => layoutGraph(graph), [graph]);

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

    return (
        <div className="flex flex-col bg-white lg:h-[calc(100dvh-3rem)] lg:flex-row">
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
                />
                <div className="absolute top-4 left-4 flex flex-wrap gap-2">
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
                    {compilations.map((work) => (
                        <ToggleButton
                            key={work.work_id}
                            pressed={expandedWorkIds.has(work.work_id)}
                            onClick={() => toggleExpanded(work.work_id)}
                        >
                            {work.title} by book
                        </ToggleButton>
                    ))}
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
                        {LEGEND.map(({ genre, label, color }) => (
                            <li
                                key={label}
                                className="flex items-center gap-1.5"
                            >
                                <StarMark
                                    rays={STAR_RAYS[genre]}
                                    color={color}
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

function StarMark({ rays, color }: { rays: number; color: string }) {
    const points = Array.from({ length: rays * 2 }, (_, i) => {
        const radius = i % 2 === 0 ? 10 : 3.5;
        const angle = (i * Math.PI) / rays;
        const x = Math.sin(angle) * radius;
        const y = -Math.cos(angle) * radius;
        return `${x.toFixed(2)},${y.toFixed(2)}`;
    });
    return (
        <svg
            aria-hidden="true"
            viewBox="-10 -10 20 20"
            className="size-3.5 dark:brightness-[2.2]"
        >
            <polygon points={points.join(" ")} fill={color} />
        </svg>
    );
}
