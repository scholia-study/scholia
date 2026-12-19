import {
    type ReactNode,
    useCallback,
    useEffect,
    useLayoutEffect,
    useMemo,
    useRef,
    useState,
} from "react";
import { StarMark } from "../../../components/StarMark";
import { BAR_SHEEN, SPINE_SHEEN } from "../../../genre";
import {
    type ExplorerGraph,
    type ExplorerLink,
    type ExplorerNode,
    formatYear,
    nodeWeight,
} from "../graph";
import {
    type Box,
    layoutLineage,
    lineageOf,
    lineWidth,
    type Size,
} from "../lineage";
import type { Target } from "../scene";
import { type ShelfFilter, shelfEntries, shelfFilters } from "../shelf";
import { CommentaryShelf, ShelfFilterField } from "./CommentaryShelf";

type Tone = "plain" | "quiet" | "refers-to" | "referenced-by" | "far" | "faded";

const STROKES: Record<Tone, string> = {
    plain: "stroke-stone-500 opacity-40",
    quiet: "stroke-stone-500 opacity-15",
    "refers-to": "stroke-refers-to dark:brightness-150",
    "referenced-by": "stroke-referenced-by dark:brightness-150",
    far: "stroke-stone-500 opacity-40",
    faded: "stroke-stone-500 opacity-5",
};

/** A little longer than the moves themselves. */
const MOVE_MS = 600;
const FADE = "transition-opacity duration-300 motion-reduce:transition-none";
const FADE_AND_MOVE =
    "transition-[opacity,left,top,width,height] duration-500 ease-out motion-reduce:transition-none";
const LINE_FADE =
    "transition-[opacity,stroke] duration-300 motion-reduce:transition-none";
const LINE_FADE_AND_MOVE =
    "transition-[opacity,stroke,d] duration-500 ease-out motion-reduce:transition-none";

const MAX_TEXT_SCALE = 1.35;
/** Narrower cards need all their room for the title. */
const ROOMY_CARD_WIDTH = 200;

interface LineageStageProps {
    controls: ReactNode;
    graph: ExplorerGraph;
    selection: Target | null;
    showIndirect: boolean;
    showCommentary: boolean;
    onSelect: (target: Target | null) => void;
}

export function LineageStage({
    controls,
    graph,
    selection,
    showIndirect,
    showCommentary,
    onSelect,
}: LineageStageProps) {
    const rootRef = useRef<HTMLDivElement>(null);
    const shelfRef = useRef<HTMLUListElement>(null);
    const chartRef = useRef<HTMLDivElement>(null);
    const stageSize = useSize(rootRef);
    const chartSize = useSize(chartRef);
    const layout = useMemo(
        () => layoutLineage(graph, chartSize),
        [graph, chartSize],
    );
    const isMoving = useJustChanged(graph, MOVE_MS);
    const textScale = Math.min(
        MAX_TEXT_SCALE,
        layout.stretch.x,
        layout.stretch.y,
    );
    const filterOptions = useMemo(() => shelfFilters(graph), [graph]);
    const strongest = useMemo(
        () =>
            Math.max(
                1,
                ...[...graph.nodes.values()]
                    .filter((n) => n.external)
                    .map((n) => n.refersTo),
            ),
        [graph],
    );
    const [filters, setFilters] = useState<ShelfFilter[]>([]);
    const tones = useMemo(
        () => tonesFor(graph, selection, showIndirect),
        [graph, selection, showIndirect],
    );

    const selectedId = selection?.type === "node" ? selection.id : undefined;
    const subjectId = useShelfSubject(graph, selection);
    const entries = useMemo(
        () =>
            shelfEntries(graph, {
                subjectId,
                filters,
                selectedId: graph.nodes.get(selectedId ?? "")?.external
                    ? selectedId
                    : undefined,
            }),
        [graph, subjectId, filters, selectedId],
    );

    const sourceLinks = useMemo(
        () => (showCommentary ? linksFromSelectedSource(graph, selection) : []),
        [graph, selection, showCommentary],
    );
    const { lines, measure } = useSourceLines(
        rootRef,
        sourceLinks,
        entries,
        layout,
    );

    // biome-ignore lint/correctness/useExhaustiveDependencies: a new subject reorders the shelf, so it starts again from the strongest
    useEffect(() => {
        shelfRef.current?.scrollTo({ left: 0 });
    }, [subjectId]);

    useEffect(() => {
        if (!selectedId) return;
        rootRef.current
            ?.querySelector(`[data-node="${CSS.escape(selectedId)}"]`)
            ?.scrollIntoView({ block: "nearest", inline: "nearest" });
    }, [selectedId]);

    const selectNode = (id: string) =>
        onSelect(id === selectedId ? null : { type: "node", id });

    const hosted = [...graph.nodes.values()].filter((n) => !n.external);
    return (
        <div
            ref={rootRef}
            className="relative flex min-h-0 flex-1 flex-col overflow-hidden"
        >
            <svg
                aria-hidden="true"
                className="pointer-events-none absolute inset-0 size-full"
            >
                {lines.map(({ id, d, width }) => (
                    <path
                        key={id}
                        d={d}
                        strokeWidth={width}
                        pathLength={1}
                        strokeDasharray={1}
                        strokeDashoffset={0}
                        className="fill-none stroke-refers-to transition-[stroke-dashoffset] duration-500 ease-out motion-reduce:transition-none dark:brightness-150 starting:[stroke-dashoffset:1]"
                    />
                ))}
            </svg>
            <div className="flex flex-wrap items-center gap-2 px-4 py-3">
                {controls}
                {showCommentary && (
                    <ShelfFilterField
                        options={filterOptions}
                        value={filters}
                        onChange={setFilters}
                    />
                )}
            </div>
            {showCommentary && (
                <CommentaryShelf
                    entries={entries}
                    subject={graph.nodes.get(subjectId ?? "")}
                    isFiltered={filters.length > 0}
                    strongest={strongest}
                    scale={shelfScale(stageSize)}
                    isFaded={(id) => isSourceFaded(graph, selection, id)}
                    selectedId={selectedId}
                    scrollRef={shelfRef}
                    onMove={measure}
                    onSelect={selectNode}
                />
            )}
            <div
                ref={chartRef}
                onScroll={measure}
                className="relative min-h-0 flex-1 overflow-auto"
            >
                <div
                    className="relative mx-auto"
                    style={{ width: layout.width, height: layout.height }}
                    onClick={({ target }) => {
                        if (!(target instanceof Element)) return;
                        if (target.closest("button")) return;
                        const line = target.closest<SVGElement>("[data-link]");
                        const id = line?.dataset.link;
                        onSelect(id ? { type: "link", id } : null);
                    }}
                >
                    <svg
                        aria-hidden="true"
                        className="absolute inset-0 overflow-visible"
                        width={layout.width}
                        height={layout.height}
                    >
                        {layout.eras.map(({ label, y }) => (
                            <path
                                key={label}
                                d={`M0 ${y}H${layout.width}`}
                                className={`stroke-stone-200 ${isMoving ? LINE_FADE_AND_MOVE : LINE_FADE}`}
                            />
                        ))}
                        {layout.paths.map(
                            ({ link, d, width, againstTime, inFan }) => (
                                <g
                                    key={link.id}
                                    data-link={link.id}
                                    className="cursor-pointer fill-none"
                                >
                                    <title>{linkTitle(graph, link)}</title>
                                    <path
                                        d={d}
                                        strokeWidth={width}
                                        strokeDasharray={
                                            againstTime ? "5 4" : undefined
                                        }
                                        className={`starting:opacity-0 ${isMoving ? LINE_FADE_AND_MOVE : LINE_FADE} ${STROKES[tones.links.get(link.id) ?? (inFan ? "quiet" : "plain")]}`}
                                    />
                                    <path
                                        d={d}
                                        strokeWidth={Math.max(8, width)}
                                        stroke="transparent"
                                    />
                                </g>
                            ),
                        )}
                    </svg>
                    {layout.eras.map(({ label, y }) => (
                        <span
                            key={label}
                            className={`pointer-events-none absolute left-1 -translate-y-full pb-0.5 leading-tight italic text-stone-500 ${isMoving ? FADE_AND_MOVE : FADE}`}
                            style={{ top: y, fontSize: 11 * textScale }}
                        >
                            {label}
                        </span>
                    ))}
                    {hosted.map((node) => {
                        const box = layout.boxes.get(node.id);
                        const Card = node.partSlug ? PartSpine : WorkCard;
                        return (
                            box && (
                                <Card
                                    key={node.id}
                                    node={node}
                                    box={box}
                                    textScale={textScale}
                                    isMoving={isMoving}
                                    tone={tones.nodes.get(node.id) ?? "plain"}
                                    selected={node.id === selectedId}
                                    onClick={() => selectNode(node.id)}
                                />
                            )
                        );
                    })}
                </div>
            </div>
        </div>
    );
}

interface CardProps {
    node: ExplorerNode;
    box: Box;
    textScale: number;
    isMoving: boolean;
    tone: Tone;
    selected: boolean;
    onClick: () => void;
}

function opacityOf(tone: Tone): string {
    if (tone === "faded") return "opacity-20 hover:opacity-60";
    return tone === "far" ? "opacity-60" : "";
}

/** One book of an opened compilation, upright; pale if nothing refers to it. */
function PartSpine({
    node,
    box,
    textScale,
    isMoving,
    tone,
    selected,
    onClick,
}: CardProps) {
    const isUnused = nodeWeight(node) === 0;
    const opacity =
        tone === "plain" && isUnused ? "opacity-45" : opacityOf(tone);
    return (
        <button
            type="button"
            data-node={node.id}
            aria-pressed={selected}
            title={node.title}
            onClick={onClick}
            className={`absolute flex cursor-pointer items-center justify-start overflow-hidden rounded-t-[2px] px-1.5 leading-none whitespace-nowrap text-fixed-white starting:opacity-0 ${isMoving ? FADE_AND_MOVE : FADE} [writing-mode:vertical-rl] ${opacity} ${selected ? "z-10 outline-2 outline-offset-1 outline-stone-800" : ""}`}
            style={{
                left: box.x,
                top: box.y,
                width: box.width,
                height: box.height,
                fontSize: 10 * textScale,
                backgroundColor: node.color,
                backgroundImage: SPINE_SHEEN,
            }}
        >
            {node.label}
        </button>
    );
}

function WorkCard({
    node,
    box,
    textScale,
    isMoving,
    tone,
    selected,
    onClick,
}: CardProps) {
    const opacity = opacityOf(tone);
    const surname = node.author?.split(" ").at(-1);
    const isRoomy = box.width >= ROOMY_CARD_WIDTH;
    return (
        <button
            type="button"
            data-node={node.id}
            aria-pressed={selected}
            title={node.title}
            onClick={onClick}
            className={`absolute flex cursor-pointer flex-col items-center justify-center rounded-[3px] text-center leading-tight text-fixed-white starting:opacity-0 ${isMoving ? FADE_AND_MOVE : FADE} ${opacity} ${isRoomy ? "px-11" : "pr-0.5 pl-3.5"} ${selected ? "outline-2 outline-offset-2 outline-stone-800" : ""}`}
            style={{
                left: box.x,
                top: box.y,
                width: box.width,
                height: box.height,
                fontSize: 10.5 * textScale,
                backgroundColor: node.color,
                backgroundImage: BAR_SHEEN,
            }}
        >
            <Tooling edge="left" />
            {isRoomy && <Tooling edge="right" />}
            {isRoomy && (
                <>
                    <GiltStar node={node} className="left-5" />
                    <GiltStar node={node} className="right-5" />
                </>
            )}
            <span className="line-clamp-2">{node.label}</span>
            {surname && (
                <span className="max-w-full truncate text-[0.95em] opacity-80">
                    {surname}, {formatYear(node)}
                </span>
            )}
        </button>
    );
}

function GiltStar({
    node,
    className,
}: {
    node: ExplorerNode;
    className: string;
}) {
    return (
        <StarMark
            genre={node.genre}
            color="var(--color-fixed-gilt)"
            className={`pointer-events-none absolute top-[29%] h-[42%] opacity-60 ${className}`}
        />
    );
}

/** The binder's tooling of the library's spines, for a book lying on its side. */
function Tooling({ edge }: { edge: "left" | "right" }) {
    const rule = "absolute inset-y-[3px] w-px bg-fixed-gilt";
    return (
        <span
            aria-hidden
            className={`pointer-events-none absolute inset-y-0 w-3 ${edge === "left" ? "left-0" : "right-0 -scale-x-100"}`}
        >
            <span className="absolute inset-y-0 left-0 w-1.5 rounded-l-[3px] bg-black/25" />
            <span className={`${rule} left-2 opacity-60`} />
            <span className={`${rule} left-[11px] opacity-35`} />
        </span>
    );
}

/**
 * True for a moment after the value changes: cards glide to a new
 * arrangement, but follow a resized window at once.
 */
function useJustChanged(value: unknown, duration: number): boolean {
    const [settled, setSettled] = useState(value);
    useEffect(() => {
        const timer = setTimeout(() => setSettled(value), duration);
        return () => clearTimeout(timer);
    }, [value, duration]);
    return settled !== value;
}

/** Read from the whole stage, as the chart's own height depends on the shelf. */
function shelfScale(stage: Size | null): number {
    if (!stage) return 1;
    const share = Math.min(stage.width / 1080, stage.height / 900);
    return Math.min(MAX_TEXT_SCALE, Math.max(1, share));
}

function useSize(ref: React.RefObject<HTMLElement | null>): Size | null {
    const [size, setSize] = useState<Size | null>(null);
    useLayoutEffect(() => {
        const element = ref.current;
        if (!element) return;
        const read = () =>
            setSize({
                width: element.clientWidth,
                height: element.clientHeight,
            });
        read();
        const observer = new ResizeObserver(read);
        observer.observe(element);
        return () => observer.disconnect();
    }, [ref]);
    return size;
}

/**
 * The hosted work the shelf is about. It outlives a move to one of its
 * sources or lines, so the shelf does not reshuffle under the reader.
 */
function useShelfSubject(
    graph: ExplorerGraph,
    selection: Target | null,
): string | null {
    const [subjectId, setSubjectId] = useState<string | null>(null);
    const node =
        selection?.type === "node" ? graph.nodes.get(selection.id) : undefined;
    const next = !selection
        ? null
        : node && !node.external
          ? node.id
          : subjectId;
    if (next !== subjectId) setSubjectId(next);
    return next;
}

function linkTitle(graph: ExplorerGraph, link: ExplorerLink): string {
    const citing = graph.nodes.get(link.citingId)?.label;
    const cited = graph.nodes.get(link.citedId)?.label;
    return `${citing} → ${cited}, ${link.total} ${link.total === 1 ? "reference" : "references"}`;
}

function linksFromSelectedSource(
    graph: ExplorerGraph,
    selection: Target | null,
): ExplorerLink[] {
    if (!selection) return [];
    return [...graph.links.values()].filter(
        (link) =>
            graph.nodes.get(link.citingId)?.external &&
            selection.id ===
                (selection.type === "node" ? link.citingId : link.id),
    );
}

function isSourceFaded(
    graph: ExplorerGraph,
    selection: Target | null,
    id: string,
): boolean {
    if (!selection) return false;
    if (selection.type === "link") {
        return graph.links.get(selection.id)?.citingId !== id;
    }
    return !!graph.nodes.get(selection.id)?.external && selection.id !== id;
}

function tonesFor(
    graph: ExplorerGraph,
    selection: Target | null,
    showIndirect: boolean,
): { nodes: Map<string, Tone>; links: Map<string, Tone> } {
    const nodes = new Map<string, Tone>();
    const links = new Map<string, Tone>();
    if (!selection) return { nodes, links };

    if (selection.type === "link") {
        const chosen = graph.links.get(selection.id);
        for (const id of graph.nodes.keys()) {
            const isEnd = id === chosen?.citingId || id === chosen?.citedId;
            nodes.set(id, isEnd ? "plain" : "faded");
        }
        for (const id of graph.links.keys()) {
            links.set(id, id === selection.id ? "refers-to" : "faded");
        }
        return { nodes, links };
    }

    const { ancestors, descendants } = lineageOf(graph, selection.id);
    for (const id of graph.nodes.keys()) {
        const steps = Math.min(
            ancestors.get(id) ?? Number.POSITIVE_INFINITY,
            descendants.get(id) ?? Number.POSITIVE_INFINITY,
        );
        const isFar = showIndirect && Number.isFinite(steps);
        nodes.set(id, steps <= 1 ? "plain" : isFar ? "far" : "faded");
    }
    for (const { id, citingId, citedId } of graph.links.values()) {
        const isOnLine =
            (ancestors.has(citingId) && ancestors.has(citedId)) ||
            (descendants.has(citingId) && descendants.has(citedId));
        links.set(
            id,
            citingId === selection.id
                ? "refers-to"
                : citedId === selection.id
                  ? "referenced-by"
                  : showIndirect && isOnLine
                    ? "far"
                    : "faded",
        );
    }
    return { nodes, links };
}

interface SourceLine {
    id: string;
    d: string;
    width: number;
}

/**
 * Lines from a selected source down to the works it refers to. Shelf and
 * chart scroll separately, so the ends are read from the page.
 */
function useSourceLines(
    rootRef: React.RefObject<HTMLDivElement | null>,
    links: ExplorerLink[],
    entries: unknown,
    layout: unknown,
) {
    const [lines, setLines] = useState<SourceLine[]>([]);
    const measure = useCallback(() => {
        const root = rootRef.current;
        if (!root || links.length === 0) {
            setLines((current) => (current.length === 0 ? current : []));
            return;
        }
        const origin = root.getBoundingClientRect();
        const rectOf = (selector: string) =>
            root.querySelector(selector)?.getBoundingClientRect();
        setLines(
            links.flatMap((link) => {
                const spine = rectOf(
                    `[data-node="${CSS.escape(link.citingId)}"]`,
                );
                const card = rectOf(
                    `[data-node="${CSS.escape(link.citedId)}"]`,
                );
                if (!spine || !card) return [];
                const x1 = spine.x + spine.width / 2 - origin.x;
                const y1 = spine.bottom - origin.y;
                const x2 = card.x + card.width / 2 - origin.x;
                const y2 = card.y - origin.y;
                const isScrolledAway = y2 < y1 + 16;
                if (isScrolledAway) return [];
                const reach = (y2 - y1) / 2;
                return {
                    id: link.id,
                    width: lineWidth(link.total),
                    d: `M${x1} ${y1}C${x1} ${y1 + reach} ${x2} ${y2 - reach} ${x2} ${y2}`,
                };
            }),
        );
    }, [rootRef, links]);

    // biome-ignore lint/correctness/useExhaustiveDependencies: filtering the shelf moves the spines, resizing moves the cards
    useLayoutEffect(measure, [measure, entries, layout]);
    useEffect(() => {
        const root = rootRef.current;
        if (!root) return;
        const observer = new ResizeObserver(measure);
        observer.observe(root);
        return () => observer.disconnect();
    }, [rootRef, measure]);
    return { lines, measure };
}
