import { useColorScheme } from "@mui/material/styles";
import { useEffect, useRef, useState } from "react";
import { type ExplorerGraph, formatYear } from "../graph";
import type { ExplorerLayout } from "../layout";
import type { ExplorerScene, PointerTarget, Target } from "../scene";

interface ExplorerStageProps {
    graph: ExplorerGraph;
    layout: ExplorerLayout;
    selection: Target | null;
    isMap: boolean;
    isFree: boolean;
    isSpinPaused: boolean;
    showLinks: boolean;
    onMapChange: (isMap: boolean) => void;
    onSelect: (target: Target | null) => void;
    onOpen: (nodeId: string) => void;
    onOpenLineage: () => void;
}

export function ExplorerStage({
    graph,
    layout,
    selection,
    isMap,
    isFree,
    isSpinPaused,
    showLinks,
    onMapChange,
    onSelect,
    onOpen,
    onOpenLineage,
}: ExplorerStageProps) {
    const hostRef = useRef<HTMLDivElement>(null);
    const labelRefs = useRef(new Map<string, HTMLElement>());
    const eraRefs = useRef(new Map<string, HTMLElement>());
    const [scene, setScene] = useState<ExplorerScene | null>(null);
    const [failed, setFailed] = useState(false);
    const [hover, setHover] = useState<PointerTarget | null>(null);
    const { colorScheme } = useColorScheme();

    const callbacks = useRef({ onSelect, onOpen, onMapChange });
    useEffect(() => {
        callbacks.current = { onSelect, onOpen, onMapChange };
    }, [onSelect, onOpen, onMapChange]);

    useEffect(() => {
        let created: ExplorerScene | null = null;
        let cancelled = false;
        import("../scene")
            .then(({ ExplorerScene }) => {
                if (cancelled || !hostRef.current) return;
                created = new ExplorerScene(hostRef.current, {
                    onHover: setHover,
                    onSelect: (target) => callbacks.current.onSelect(target),
                    onOpen: (id) => callbacks.current.onOpen(id),
                    onMapChange: (next) => callbacks.current.onMapChange(next),
                });
                setScene(created);
            })
            .catch(() => setFailed(true));
        return () => {
            cancelled = true;
            created?.dispose();
        };
    }, []);

    useEffect(() => {
        if (!scene) return;
        scene.setLabels(
            labelRefs.current,
            layout.eras.flatMap((mark) => {
                const element = eraRefs.current.get(mark.period);
                return element ? [{ element, mark }] : [];
            }),
        );
        scene.setGraph(graph, layout);
    }, [scene, graph, layout]);

    useEffect(() => scene?.setSelection(selection), [scene, selection]);
    useEffect(() => scene?.setMap(isMap), [scene, isMap]);
    useEffect(() => scene?.setFree(isFree), [scene, isFree]);
    useEffect(() => scene?.setSpinPaused(isSpinPaused), [scene, isSpinPaused]);
    useEffect(() => scene?.setLinksShown(showLinks), [scene, showLinks]);
    useEffect(
        () => scene?.setDark(colorScheme === "dark"),
        [scene, colorScheme],
    );

    return (
        <div
            ref={hostRef}
            className="absolute inset-0 overflow-hidden select-none"
        >
            {failed ? (
                <div className="absolute inset-0 grid place-content-center justify-items-center gap-3 p-8 text-center text-sm text-stone-500">
                    <p>
                        The 3D view needs WebGL, which this browser does not
                        provide.
                    </p>
                    <button
                        type="button"
                        onClick={onOpenLineage}
                        className="cursor-pointer underline hover:text-stone-900"
                    >
                        Open the lineage view instead
                    </button>
                </div>
            ) : (
                <div
                    className={`pointer-events-none absolute inset-0 transition-opacity duration-700 ${scene ? "" : "opacity-0"}`}
                >
                    {layout.eras.map(({ period }) => (
                        <span
                            key={period}
                            ref={(element) => {
                                if (element)
                                    eraRefs.current.set(period, element);
                                return () => {
                                    eraRefs.current.delete(period);
                                };
                            }}
                            className="absolute top-0 left-0 whitespace-nowrap text-xs italic text-stone-500 [text-shadow:0_0_3px_var(--color-white),0_0_3px_var(--color-white),0_0_6px_var(--color-white)]"
                        >
                            {period}
                        </span>
                    ))}
                    {[...graph.nodes.values()].map((node) => (
                        <button
                            key={node.id}
                            type="button"
                            ref={(element) => {
                                if (element) {
                                    labelRefs.current.set(node.id, element);
                                }
                                return () => {
                                    labelRefs.current.delete(node.id);
                                };
                            }}
                            onClick={() =>
                                onSelect({ type: "node", id: node.id })
                            }
                            onDoubleClick={() => onOpen(node.id)}
                            className={`pointer-events-auto absolute top-0 left-0 cursor-pointer whitespace-nowrap px-1 text-stone-800 [text-shadow:0_0_3px_var(--color-white),0_0_3px_var(--color-white),0_0_6px_var(--color-white)] hover:underline transition-opacity data-[faded=true]:opacity-10 ${node.partSlug ? "text-[10px]" : "text-xs"} ${selection?.id === node.id ? "font-bold" : ""}`}
                        >
                            {node.label}
                        </button>
                    ))}
                </div>
            )}
            {hover && <HoverCard hover={hover} graph={graph} />}
        </div>
    );
}

function HoverCard({
    hover,
    graph,
}: {
    hover: PointerTarget;
    graph: ExplorerGraph;
}) {
    const content = hoverContent(hover, graph);
    if (!content) return null;
    return (
        <div
            className="pointer-events-none absolute top-0 left-0 z-10 max-w-64 border border-stone-200 bg-white px-3 py-2 text-xs text-stone-600 shadow-sm"
            style={{
                transform: `translate(${hover.x + 14}px, ${hover.y + 14}px)`,
            }}
        >
            <div className="text-stone-900">{content.title}</div>
            <div>{content.detail}</div>
        </div>
    );
}

function hoverContent(hover: PointerTarget, graph: ExplorerGraph) {
    if (hover.type === "link") {
        const link = graph.links.get(hover.id);
        if (!link) return null;
        const citing = graph.nodes.get(link.citingId);
        const cited = graph.nodes.get(link.citedId);
        return {
            title: `${citing?.label} → ${cited?.label}`,
            detail: `${link.total} ${link.total === 1 ? "reference" : "references"}`,
        };
    }
    const node = graph.nodes.get(hover.id);
    if (!node) return null;
    return {
        title: node.title,
        detail: node.expandable
            ? "Double-click to show its books"
            : [node.author ?? node.partOf, formatYear(node)]
                  .filter(Boolean)
                  .join(", "),
    };
}
