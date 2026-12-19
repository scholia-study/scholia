import Autocomplete, { createFilterOptions } from "@mui/material/Autocomplete";
import TextField from "@mui/material/TextField";
import Tooltip from "@mui/material/Tooltip";
import { type RefObject, useLayoutEffect, useRef } from "react";
import { SPINE_SHEEN } from "../../../genre";
import { type ExplorerNode, formatYear } from "../graph";
import { type ShelfEntry, type ShelfFilter, surnameOf } from "../shelf";
import { linkStrength } from "../strength";

/** An author's name finds their works as well. */
const matchOptions = createFilterOptions<ShelfFilter>({
    stringify: (o) =>
        o.type === "source" ? `${o.label} ${o.author ?? ""}` : o.label,
});

const SPINE_WIDTH = 30;
const SPINE_HEIGHT = 104;
const SPINE_REACH = 52;

interface CommentaryShelfProps {
    entries: ShelfEntry[];
    subject: ExplorerNode | undefined;
    isFiltered: boolean;
    /** The most references any source makes, so lengths compare across works. */
    strongest: number;
    /** Larger than 1 on a large screen. */
    scale: number;
    isFaded: (id: string) => boolean;
    selectedId: string | undefined;
    scrollRef: RefObject<HTMLUListElement | null>;
    /** The spines have moved on the page. */
    onMove: () => void;
    onSelect: (id: string) => void;
}

export function CommentaryShelf({
    entries,
    subject,
    isFiltered,
    strongest,
    scale,
    isFaded,
    selectedId,
    scrollRef,
    onMove,
    onSelect,
}: CommentaryShelfProps) {
    useSlidingSpines(scrollRef, entries, onMove);
    return (
        <section aria-label="Commentary" className="relative shrink-0">
            <p
                className="px-4 pb-1.5 text-center text-xs text-stone-500"
                aria-live="polite"
            >
                {subject
                    ? `${entries.length} on ${subject.label}, most references first`
                    : `${entries.length} commentaries, oldest first`}
            </p>
            <ul
                ref={scrollRef}
                onScroll={onMove}
                className="flex overflow-x-auto px-4"
                style={{
                    gap: 4 * scale ** 2,
                    height: (SPINE_HEIGHT + SPINE_REACH + 36) * scale,
                    fontSize: 11 * scale,
                }}
            >
                {entries.map(({ node, count }) => (
                    <li
                        key={node.id}
                        data-spine={node.id}
                        className="shrink-0 transition-opacity duration-500 first:ml-auto last:mr-auto motion-reduce:transition-none starting:opacity-0"
                        style={{ width: SPINE_WIDTH * scale }}
                    >
                        <Spine
                            node={node}
                            count={count}
                            scale={scale}
                            reach={
                                linkStrength(count) / linkStrength(strongest)
                            }
                            faded={isFaded(node.id)}
                            selected={node.id === selectedId}
                            onClick={() => onSelect(node.id)}
                        />
                    </li>
                ))}
                {entries.length === 0 && (
                    <li className="mx-auto text-sm text-stone-500">
                        {isFiltered
                            ? "None of the chosen commentaries refer to this work."
                            : "No commentary refers to this work yet."}
                    </li>
                )}
            </ul>
        </section>
    );
}

/** Spines that stay on the shelf slide to their new place in the order. */
function useSlidingSpines(
    shelfRef: RefObject<HTMLUListElement | null>,
    entries: ShelfEntry[],
    onMove: () => void,
) {
    const places = useRef(new Map<string, number>());
    const onMoveRef = useRef(onMove);
    onMoveRef.current = onMove;

    // biome-ignore lint/correctness/useExhaustiveDependencies: places change with the entries
    useLayoutEffect(() => {
        const shelf = shelfRef.current;
        if (!shelf) return;
        const before = places.current;
        places.current = new Map();
        const isStill = matchMedia("(prefers-reduced-motion: reduce)").matches;
        const slides: Animation[] = [];
        for (const spine of shelf.querySelectorAll<HTMLElement>(
            "[data-spine]",
        )) {
            const id = spine.dataset.spine ?? "";
            const left = spine.offsetLeft;
            places.current.set(id, left);
            const from = before.get(id);
            if (isStill || from === undefined || from === left) continue;
            slides.push(
                spine.animate(
                    { transform: [`translateX(${from - left}px)`, "none"] },
                    { duration: 500, easing: "ease-out" },
                ),
            );
        }
        Promise.all(slides.map((s) => s.finished)).then(
            () => onMoveRef.current(),
            () => {},
        );
        return () => {
            for (const slide of slides) slide.cancel();
        };
    }, [shelfRef, entries]);
}

export function ShelfFilterField({
    options,
    value,
    onChange,
}: {
    options: ShelfFilter[];
    value: ShelfFilter[];
    onChange: (filters: ShelfFilter[]) => void;
}) {
    return (
        <Autocomplete
            multiple
            size="small"
            limitTags={2}
            className="w-full sm:ml-auto sm:w-72"
            sx={{
                "& .MuiInputBase-root, & .MuiChip-root": {
                    fontFamily: "inherit",
                    fontSize: 12,
                },
            }}
            options={options}
            filterOptions={matchOptions}
            value={value}
            onChange={(_, next) => onChange(next)}
            groupBy={(o) => (o.type === "author" ? "Authors" : "Works")}
            getOptionKey={(o) => `${o.type}:${o.value}`}
            getOptionLabel={(o) => o.label}
            isOptionEqualToValue={(a, b) =>
                a.type === b.type && a.value === b.value
            }
            renderOption={({ key, ...props }, option) => (
                <li key={key} {...props}>
                    <span className="flex-1 text-xs">{option.label}</span>
                    {option.type === "author" && option.count > 1 && (
                        <span className="text-xs text-stone-500">
                            {option.count} works
                        </span>
                    )}
                </li>
            )}
            renderInput={(params) => (
                <TextField
                    {...params}
                    variant="standard"
                    placeholder={
                        value.length === 0 ? "Filter by author or work" : ""
                    }
                    slotProps={{
                        ...params.slotProps,
                        htmlInput: {
                            ...params.slotProps.htmlInput,
                            "aria-label":
                                "Filter commentaries by author or work",
                        },
                    }}
                />
            )}
        />
    );
}

function Spine({
    node,
    count,
    scale,
    reach,
    faded,
    selected,
    onClick,
}: {
    node: ExplorerNode;
    count: number;
    scale: number;
    /** How far it hangs down, as a share of the strongest on the shelf. */
    reach: number;
    faded: boolean;
    selected: boolean;
    onClick: () => void;
}) {
    const byline = [node.author, formatYear(node)].filter(Boolean).join(", ");
    return (
        <Tooltip
            title={
                <>
                    {node.title}
                    <br />
                    {byline}
                </>
            }
        >
            <button
                type="button"
                data-node={node.id}
                aria-pressed={selected}
                aria-label={`${node.title}, ${byline}. ${count} references`}
                onClick={onClick}
                className={`block w-full cursor-pointer transition-opacity duration-300 motion-reduce:transition-none ${faded ? "opacity-20 hover:opacity-60" : ""}`}
            >
                <span
                    className={`flex w-full items-center justify-between overflow-hidden rounded-b-[3px] px-2 leading-none whitespace-nowrap text-fixed-white transition-[height] duration-300 [writing-mode:vertical-rl] motion-reduce:transition-none ${selected ? "outline-2 -outline-offset-2 outline-fixed-gilt" : ""}`}
                    style={{
                        height: (SPINE_HEIGHT + SPINE_REACH * reach) * scale,
                        backgroundColor: node.color,
                        backgroundImage: SPINE_SHEEN,
                    }}
                >
                    <span className="min-h-0 overflow-hidden text-ellipsis">
                        {surnameOf(node)}
                    </span>
                    <span>{node.year}</span>
                </span>
                <span className="mt-1 block text-center leading-tight tabular-nums text-referenced-by dark:brightness-150">
                    {count}
                </span>
            </button>
        </Tooltip>
    );
}
