import ArrowBackOutlined from "@mui/icons-material/ArrowBackOutlined";
import { Link } from "@tanstack/react-router";
import { type ReactNode, useState } from "react";
import type { ResourceType } from "../../../api/model";
import { StarMark } from "../../../components/StarMark";
import {
    type ExplorerGraph,
    type ExplorerLink,
    type ExplorerNode,
    formatYear,
    nodeWeight,
} from "../graph";
import { KINDS } from "../kinds";
import type { Target } from "../scene";
import { linkStrength } from "../strength";
import { PassageList } from "./PassageList";

interface PanelProps {
    graph: ExplorerGraph;
    onSelect: (target: Target | null) => void;
}

export function ExplorerPanel({
    graph,
    selection,
    menu,
    status,
    onSelect,
}: PanelProps & {
    selection: Target | null;
    menu: ReactNode;
    /** What the filters leave, while any is set. */
    status: ReactNode;
}) {
    const node =
        selection?.type === "node" ? graph.nodes.get(selection.id) : undefined;
    const link =
        selection?.type === "link" ? graph.links.get(selection.id) : undefined;
    return (
        <div className="px-5 pb-5 text-sm text-stone-700">
            <header className="z-10 mb-2 bg-white pt-4 pb-2 lg:sticky lg:top-0">
                <div className="flex items-center justify-between gap-3">
                    {node || link ? (
                        <button
                            type="button"
                            onClick={() => onSelect(null)}
                            className="flex cursor-pointer items-center gap-1.5 text-xs text-stone-500 hover:text-stone-900 hover:underline"
                        >
                            <ArrowBackOutlined sx={{ fontSize: 18 }} />
                            All works
                        </button>
                    ) : (
                        <h1 className="text-lg font-bold text-stone-900">
                            Reference Explorer
                        </h1>
                    )}
                    {menu}
                </div>
                {status}
            </header>
            {node ? (
                <NodeDetails node={node} graph={graph} onSelect={onSelect} />
            ) : link ? (
                <LinkDetails
                    key={link.id}
                    link={link}
                    graph={graph}
                    onSelect={onSelect}
                />
            ) : (
                <Directory graph={graph} onSelect={onSelect} />
            )}
        </div>
    );
}

function Directory({ graph, onSelect }: PanelProps) {
    const nodes = [...graph.nodes.values()].sort(
        (a, b) =>
            (b.year ?? Number.NEGATIVE_INFINITY) -
                (a.year ?? Number.NEGATIVE_INFINITY) || 0,
    );
    return (
        <>
            <p className="mb-5 leading-relaxed text-stone-600">
                How the texts on Scholia refer to one another. The oldest stand
                at the foot and later ones grow above them. The thicker a line,
                the more references it carries.
            </p>
            <ul className="space-y-0.5">
                {nodes.map((node) => (
                    <NodeRow
                        key={node.id}
                        node={node}
                        count={nodeWeight(node)}
                        onClick={() => onSelect({ type: "node", id: node.id })}
                    />
                ))}
            </ul>
        </>
    );
}

function NodeDetails({
    node,
    graph,
    onSelect,
}: PanelProps & { node: ExplorerNode }) {
    const links = [...graph.links.values()].sort((a, b) => b.total - a.total);
    const byline = [node.author ?? node.partOf, formatYear(node)]
        .filter(Boolean)
        .join(", ");
    return (
        <>
            <Swatch color={node.color} className="mb-2 h-1 w-10" />
            <h2 className="text-lg font-bold text-stone-900">{node.title}</h2>
            {byline && <p className="text-stone-500">{byline}</p>}
            {node.bookSlug && (
                <p className="mt-2">
                    <ReadLink node={node} bookSlug={node.bookSlug} />
                </p>
            )}
            <LinkList
                heading="Refers to"
                links={links.filter((l) => l.citingId === node.id)}
                otherEnd={(l) => graph.nodes.get(l.citedId)}
                onSelect={onSelect}
            />
            <LinkList
                heading="Referenced by"
                links={links.filter((l) => l.citedId === node.id)}
                otherEnd={(l) => graph.nodes.get(l.citingId)}
                onSelect={onSelect}
            />
            {nodeWeight(node) === 0 && (
                <p className="mt-5 text-stone-500">No references yet.</p>
            )}
        </>
    );
}

function ReadLink({
    node,
    bookSlug,
}: {
    node: ExplorerNode;
    bookSlug: string;
}) {
    const className = "underline hover:text-stone-900";
    return node.partSlug ? (
        <Link
            to="/books/$bookSlug/$nodeSlug"
            params={{ bookSlug, nodeSlug: node.partSlug }}
            className={className}
        >
            Read {node.title}
        </Link>
    ) : (
        <Link to="/books/$bookSlug" params={{ bookSlug }} className={className}>
            Open the text
        </Link>
    );
}

function LinkList({
    heading,
    links,
    otherEnd,
    onSelect,
}: {
    heading: string;
    links: ExplorerLink[];
    otherEnd: (link: ExplorerLink) => ExplorerNode | undefined;
    onSelect: (target: Target) => void;
}) {
    if (links.length === 0) return null;
    const strongest = linkStrength(links[0].total);
    return (
        <section className="mt-5">
            <h3 className="mb-1 text-xs text-stone-500">{heading}</h3>
            <ul className="space-y-0.5">
                {links.map((link) => {
                    const node = otherEnd(link);
                    return (
                        node && (
                            <NodeRow
                                key={link.id}
                                node={node}
                                count={link.total}
                                share={linkStrength(link.total) / strongest}
                                onClick={() =>
                                    onSelect({ type: "link", id: link.id })
                                }
                            />
                        )
                    );
                })}
            </ul>
        </section>
    );
}

function LinkDetails({
    link,
    graph,
    onSelect,
}: PanelProps & { link: ExplorerLink }) {
    const citing = graph.nodes.get(link.citingId);
    const cited = graph.nodes.get(link.citedId);
    const [kind, setKind] = useState<ResourceType>();
    if (!citing || !cited) return null;
    const end = (node: ExplorerNode): ReactNode => (
        <button
            type="button"
            onClick={() => onSelect({ type: "node", id: node.id })}
            className="flex w-full cursor-pointer items-baseline gap-2 text-left text-base font-bold text-stone-900 hover:underline"
        >
            <NodeMark node={node} />
            {node.title}
        </button>
    );
    return (
        <>
            {end(citing)}
            <p className="my-1 pl-6 text-xs text-stone-500">refers to</p>
            {end(cited)}
            <div className="mt-5 mb-2 flex h-1.5 gap-0.5">
                {KINDS.map(({ type, color }) => (
                    <span
                        key={type}
                        style={{
                            flexGrow: link.counts[type],
                            background: color,
                        }}
                    />
                ))}
            </div>
            <fieldset className="-mx-2 mb-5">
                <legend className="sr-only">Kind of reference</legend>
                <KindFilter
                    label="All references"
                    count={link.total}
                    pressed={kind === undefined}
                    onClick={() => setKind(undefined)}
                />
                {KINDS.map(({ type, label, color }) => (
                    <KindFilter
                        key={type}
                        label={label}
                        color={color}
                        count={link.counts[type]}
                        pressed={kind === type}
                        onClick={() => setKind(type)}
                    />
                ))}
            </fieldset>
            <PassageList citing={citing} cited={cited} kind={kind} />
        </>
    );
}

function KindFilter({
    label,
    color = "transparent",
    count,
    pressed,
    onClick,
}: {
    label: string;
    color?: string;
    count: number;
    pressed: boolean;
    onClick: () => void;
}) {
    return (
        <button
            type="button"
            aria-pressed={pressed}
            disabled={count === 0}
            onClick={onClick}
            className="flex w-full cursor-pointer items-center gap-2 rounded px-2 py-1 text-left hover:bg-stone-50 disabled:cursor-default disabled:opacity-50 disabled:hover:bg-transparent aria-pressed:bg-stone-100 aria-pressed:text-stone-950"
        >
            <span
                aria-hidden
                className="size-2 shrink-0"
                style={{ background: color }}
            />
            <span className="flex-1">{label}</span>
            <span className="tabular-nums">{count}</span>
        </button>
    );
}

function NodeRow({
    node,
    count,
    share,
    onClick,
}: {
    node: ExplorerNode;
    count: number;
    /** Strength next to its list, drawn as a bar under the row. */
    share?: number;
    onClick: () => void;
}) {
    return (
        <li>
            <button
                type="button"
                onClick={onClick}
                className="relative flex w-full cursor-pointer items-baseline gap-2 py-1 text-left hover:text-stone-950 hover:underline"
            >
                <NodeMark node={node} />
                <span className="min-w-0 flex-1">{node.label}</span>
                <span className="text-xs tabular-nums text-stone-500">
                    {count}
                </span>
                {share !== undefined && (
                    <Swatch
                        color={node.color}
                        className="absolute bottom-0 left-6 h-px opacity-50"
                        width={`calc(${share} * (100% - 1.5rem))`}
                    />
                )}
            </button>
        </li>
    );
}

/** The star of a work's genre; a commentary has none, so it gets a dot. */
function NodeMark({ node }: { node: ExplorerNode }) {
    return (
        <span className="flex h-5 w-4 shrink-0 items-center justify-center self-start">
            {node.external ? (
                <Swatch color={node.color} className="size-2 rounded-full" />
            ) : (
                <StarMark
                    genre={node.genre}
                    color={node.color}
                    className="size-4 dark:brightness-[2.2]"
                />
            )}
        </span>
    );
}

/** Genre colours are tuned for paper; dark mode lifts them off the ground. */
function Swatch({
    color,
    className,
    width,
}: {
    color: string;
    className: string;
    width?: string;
}) {
    return (
        <span
            aria-hidden
            className={`block shrink-0 dark:brightness-[2.2] ${className}`}
            style={{ background: color, width }}
        />
    );
}
