import useMediaQuery from "@mui/material/useMediaQuery";
import { useMemo, useState } from "react";
import type { ReferenceGraphResponse } from "../../../api/model";
import { StarMark } from "../../../components/StarMark";
import { GENRE_RAMPS, SCRIPTURE_ACCENT, type WorkGenre } from "../../../genre";
import {
    isFiltering,
    type LibraryFilter,
    LibraryFilterFields,
    NO_FILTER,
} from "../../library";
import {
    filterableWorks,
    filterReferences,
    filterSources,
    referenceFilterOptions,
} from "../filter";
import { buildGraph } from "../graph";
import { layoutGraph } from "../layout";
import type { Target } from "../scene";
import { type ShelfFilter, shelfFilters } from "../shelf";
import { ShelfFilterField } from "./CommentaryShelf";
import { ExplorerMenu, MenuSection, MenuSwitch } from "./ExplorerMenu";
import { ExplorerPanel } from "./ExplorerPanel";
import { ExplorerStage } from "./ExplorerStage";
import { FilterHint } from "./FilterHint";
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
    const [filter, setFilter] = useState<LibraryFilter>(NO_FILTER);
    const [sources, setSources] = useState<ShelfFilter[]>([]);
    const [showExternal, setShowExternal] = useState(true);
    const [isMap, setIsMap] = useState(false);
    const [isFree, setIsFree] = useState(false);
    const [isSpinPaused, setIsSpinPaused] = useState(false);
    const [showLinks, setShowLinks] = useState(true);
    const [chosen, setSelection] = useState<Target | null>(null);
    // Neither stage works on a phone, so small screens get the panel alone.
    // Server and first client render report false, keeping hydration stable.
    const isWide = useMediaQuery("(min-width:1024px)");

    const options = useMemo(() => referenceFilterOptions(data), [data]);
    const sourceOptions = useMemo(() => shelfFilters(data.works), [data]);
    const filtered = useMemo(
        () => filterReferences(data, filter),
        [data, filter],
    );
    const shown = useMemo(
        () => filterSources(filtered, sources),
        [filtered, sources],
    );
    const graph = useMemo(
        () => buildGraph(shown, { expandedWorkIds, showExternal }),
        [shown, expandedWorkIds, showExternal],
    );
    // A chosen work leaves the graph when it is filtered out or hidden.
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

    const shownCount = filterableWorks(filtered).length;
    const totalCount = filterableWorks(data).length;
    const isCommentaryFiltered = showExternal && sources.length > 0;
    const clearFilters = () => {
        setFilter(NO_FILTER);
        setSources([]);
    };

    const menu = (
        <ExplorerMenu label="Filters">
            {isWide && (
                <MenuSection title="View">
                    <fieldset className="flex">
                        <legend className="sr-only">View</legend>
                        {VIEWS.map(({ value, label }) => (
                            <button
                                key={value}
                                type="button"
                                aria-pressed={view === value}
                                onClick={() => onViewChange(value)}
                                className="flex-1 cursor-pointer border border-stone-300 bg-white px-3 py-1 text-xs text-stone-600 first-of-type:rounded-l last:rounded-r last:border-l-0 hover:text-stone-900 aria-pressed:border-stone-800 aria-pressed:bg-stone-800 aria-pressed:text-white"
                            >
                                {label}
                            </button>
                        ))}
                    </fieldset>
                    {!isLineage && (
                        <div className="mt-2">
                            <MenuSwitch checked={isMap} onChange={setIsMap}>
                                Flat map
                            </MenuSwitch>
                            <MenuSwitch checked={isFree} onChange={setIsFree}>
                                Free camera
                            </MenuSwitch>
                            <MenuSwitch
                                checked={isSpinPaused}
                                onChange={setIsSpinPaused}
                            >
                                Pause rotation
                            </MenuSwitch>
                            <MenuSwitch
                                checked={showLinks}
                                onChange={setShowLinks}
                            >
                                Links
                            </MenuSwitch>
                        </div>
                    )}
                </MenuSection>
            )}
            <MenuSection title="Works">
                <LibraryFilterFields
                    filter={filter}
                    onChange={setFilter}
                    {...options}
                />
                <div className="mt-2">
                    {compilations.map((work) => (
                        <MenuSwitch
                            key={work.work_id}
                            checked={expandedWorkIds.has(work.work_id)}
                            onChange={() => toggleExpanded(work.work_id)}
                        >
                            {work.title} by book
                        </MenuSwitch>
                    ))}
                </div>
            </MenuSection>
            {hasExternal && (
                <MenuSection title="Commentaries">
                    <MenuSwitch
                        checked={showExternal}
                        onChange={setShowExternal}
                    >
                        External sources
                    </MenuSwitch>
                    {showExternal && (
                        <div className="mt-1">
                            <ShelfFilterField
                                options={sourceOptions}
                                value={sources}
                                onChange={setSources}
                            />
                        </div>
                    )}
                </MenuSection>
            )}
        </ExplorerMenu>
    );

    const status = (isFiltering(filter) || isCommentaryFiltered) && (
        <p className="mt-1.5 flex justify-between gap-3 text-xs text-stone-500">
            <span aria-live="polite">
                {shownCount} of {totalCount} works
                {isCommentaryFiltered && ", chosen commentaries"}
            </span>
            <button
                type="button"
                onClick={clearFilters}
                className="shrink-0 cursor-pointer hover:text-stone-900 hover:underline"
            >
                Clear filters
            </button>
        </p>
    );

    return (
        <div className="flex flex-col bg-white lg:h-[calc(100dvh-3rem)] lg:flex-row">
            {!isWide ? (
                <div className="hidden flex-1 lg:block" />
            ) : isLineage ? (
                <div className="flex h-[85dvh] min-w-0 flex-1 flex-col lg:h-auto">
                    <LineageStage
                        graph={graph}
                        selection={selection}
                        showCommentary={hasExternal && showExternal}
                        isCommentaryFiltered={isCommentaryFiltered}
                        hint={
                            !isFiltering(filter) && (
                                <FilterHint
                                    eras={options.eras}
                                    onChoose={(era) =>
                                        setFilter({
                                            ...NO_FILTER,
                                            eras: new Set([era]),
                                        })
                                    }
                                />
                            )
                        }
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
            <aside className="border-stone-200 lg:w-96 lg:shrink-0 lg:overflow-y-auto lg:border-l">
                <ExplorerPanel
                    graph={graph}
                    selection={selection}
                    menu={menu}
                    status={status}
                    onSelect={setSelection}
                />
            </aside>
        </div>
    );
}
