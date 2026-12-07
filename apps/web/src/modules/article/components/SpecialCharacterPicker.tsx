import { activeEditor$, useCellValue } from "@mdxeditor/editor";
import { Popover, Tooltip } from "@mui/material";
import { $getSelection, $isRangeSelection } from "lexical";
import { useRef } from "react";

const CHARACTER_GROUPS: { label: string; chars: [string, string][] }[] = [
    {
        label: "Dashes & punctuation",
        chars: [
            ["—", "Em dash"],
            ["–", "En dash"],
            ["…", "Ellipsis"],
            ["·", "Middle dot"],
            ["×", "Multiplication sign"],
            ["°", "Degree"],
            ["′", "Prime"],
            ["″", "Double prime"],
        ],
    },
    {
        label: "Quotation marks",
        chars: [
            ["“", "Left double quote"],
            ["”", "Right double quote"],
            ["‘", "Left single quote"],
            ["’", "Right single quote / apostrophe"],
            ["„", "Low double quote (German)"],
            ["‚", "Low single quote (German)"],
            ["«", "Left guillemet"],
            ["»", "Right guillemet"],
        ],
    },
    {
        label: "Scholarly",
        chars: [
            ["§", "Section"],
            ["¶", "Pilcrow"],
            ["†", "Dagger"],
            ["‡", "Double dagger"],
            ["⟨", "Left angle bracket"],
            ["⟩", "Right angle bracket"],
            ["→", "Right arrow"],
            ["↔", "Left-right arrow"],
        ],
    },
];

const COLUMNS = 8;
const CHARACTER_COUNT = CHARACTER_GROUPS.reduce(
    (n, group) => n + group.chars.length,
    0,
);

/** Arrow keys and vim's hjkl move through the grid as one 8-wide block.
 *  Keyed by `code`, so Alt+hjkl works too: on macOS Option+h types ˙, and
 *  browser vim extensions (Vimium) swallow plain hjkl outside text fields. */
const GRID_STEP: Record<string, number> = {
    ArrowLeft: -1,
    KeyH: -1,
    ArrowRight: 1,
    KeyL: 1,
    ArrowUp: -COLUMNS,
    KeyK: -COLUMNS,
    ArrowDown: COLUMNS,
    KeyJ: COLUMNS,
};

interface SpecialCharacterPickerProps {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Hands the caret back to the text once the picker closes. */
    onDone: () => void;
}

export function SpecialCharacterPicker({
    open,
    onOpenChange,
    onDone,
}: SpecialCharacterPickerProps) {
    const editor = useCellValue(activeEditor$);
    const anchorRef = useRef<HTMLButtonElement>(null);
    const cells = useRef<(HTMLButtonElement | null)[]>([]);

    const close = () => onOpenChange(false);

    // Typed at the caret the editor kept while the picker had focus, which
    // leaves the caret just after it (insertMarkdown$ would drop the caret
    // when the editor is unfocused).
    const insert = (char: string) => {
        editor?.update(() => {
            const selection = $getSelection();
            if ($isRangeSelection(selection)) selection.insertText(char);
        });
    };

    const moveFocus = (e: React.KeyboardEvent) => {
        const step = GRID_STEP[e.code];
        if (!step || e.ctrlKey || e.metaKey || e.shiftKey) return;
        e.preventDefault();
        const current = cells.current.indexOf(
            document.activeElement as HTMLButtonElement,
        );
        const next = Math.min(
            CHARACTER_COUNT - 1,
            Math.max(0, (current < 0 ? 0 : current) + step),
        );
        cells.current[next]?.focus();
    };

    let index = 0;
    return (
        <>
            <button
                ref={anchorRef}
                type="button"
                onClick={() => onOpenChange(true)}
                className="px-2 py-1 text-xs rounded hover:bg-stone-200 text-stone-600"
                title="Insert special character (Ctrl+/ or ⌘/)"
                aria-haspopup="dialog"
            >
                Ω
            </button>
            <Popover
                open={open}
                anchorEl={anchorRef.current}
                onClose={close}
                disableRestoreFocus
                anchorOrigin={{ vertical: "bottom", horizontal: "left" }}
                slotProps={{
                    transition: {
                        onEntered: () => cells.current[0]?.focus(),
                        // Not before: while open, the popover's focus trap
                        // pulls focus straight back out of the editor.
                        onExited: onDone,
                    },
                }}
            >
                <div className="p-3 space-y-3" onKeyDown={moveFocus}>
                    {CHARACTER_GROUPS.map((group) => (
                        <div key={group.label}>
                            <p className="mb-1 text-[0.65rem] uppercase tracking-widest text-stone-400">
                                {group.label}
                            </p>
                            <div className="grid grid-cols-8 gap-1">
                                {group.chars.map(([char, name]) => {
                                    const cell = index++;
                                    return (
                                        <Tooltip
                                            key={char}
                                            title={name}
                                            placement="top"
                                            disableInteractive
                                        >
                                            <button
                                                ref={(node) => {
                                                    cells.current[cell] = node;
                                                }}
                                                type="button"
                                                aria-label={name}
                                                onClick={() => {
                                                    insert(char);
                                                    close();
                                                }}
                                                className="size-8 rounded font-serif text-base text-stone-700 hover:bg-stone-100 focus:bg-stone-200 focus:outline-2 focus:outline-stone-500"
                                            >
                                                {char}
                                            </button>
                                        </Tooltip>
                                    );
                                })}
                            </div>
                        </div>
                    ))}
                    <p className="text-[0.65rem] text-stone-400">
                        Arrows or (Alt+) h j k l to move · Enter to insert · Esc
                        to close
                    </p>
                </div>
            </Popover>
        </>
    );
}
