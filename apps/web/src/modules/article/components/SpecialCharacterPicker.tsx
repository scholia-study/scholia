import { insertMarkdown$, usePublisher } from "@mdxeditor/editor";
import { Popover, Tooltip } from "@mui/material";
import { useState } from "react";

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

export function SpecialCharacterPicker() {
    const insertMarkdown = usePublisher(insertMarkdown$);
    const [anchorEl, setAnchorEl] = useState<HTMLElement | null>(null);

    return (
        <>
            <button
                type="button"
                onClick={(e) => setAnchorEl(e.currentTarget)}
                className="px-2 py-1 text-xs rounded hover:bg-stone-200 text-stone-600"
                title="Insert special character"
                aria-haspopup="dialog"
            >
                Ω
            </button>
            <Popover
                open={!!anchorEl}
                anchorEl={anchorEl}
                onClose={() => setAnchorEl(null)}
                anchorOrigin={{ vertical: "bottom", horizontal: "left" }}
            >
                <div className="p-3 space-y-3">
                    {CHARACTER_GROUPS.map((group) => (
                        <div key={group.label}>
                            <p className="mb-1 text-[0.65rem] uppercase tracking-widest text-stone-400">
                                {group.label}
                            </p>
                            <div className="grid grid-cols-8 gap-1">
                                {group.chars.map(([char, name]) => (
                                    <Tooltip
                                        key={char}
                                        title={name}
                                        placement="top"
                                        disableInteractive
                                    >
                                        <button
                                            type="button"
                                            aria-label={name}
                                            onClick={() => {
                                                setAnchorEl(null);
                                                insertMarkdown(char);
                                            }}
                                            className="size-8 rounded font-serif text-base text-stone-700 hover:bg-stone-100"
                                        >
                                            {char}
                                        </button>
                                    </Tooltip>
                                ))}
                            </div>
                        </div>
                    ))}
                </div>
            </Popover>
        </>
    );
}
