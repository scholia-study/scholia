import TuneOutlined from "@mui/icons-material/TuneOutlined";
import Popover from "@mui/material/Popover";
import Switch from "@mui/material/Switch";
import { type ReactNode, useState } from "react";

/** Everything that changes what the explorer shows, behind one button. */
export function ExplorerMenu({
    label,
    children,
}: {
    label: string;
    children: ReactNode;
}) {
    const [anchor, setAnchor] = useState<HTMLElement | null>(null);
    return (
        <>
            <button
                type="button"
                aria-haspopup="dialog"
                aria-expanded={anchor !== null}
                onClick={(e) => setAnchor(e.currentTarget)}
                className="flex shrink-0 cursor-pointer items-center gap-1.5 rounded border border-stone-300 px-2.5 py-1 text-xs text-stone-600 hover:border-stone-500 hover:text-stone-900 aria-expanded:border-stone-800 aria-expanded:text-stone-900"
            >
                <TuneOutlined sx={{ fontSize: 16 }} />
                {label}
            </button>
            <Popover
                open={anchor !== null}
                anchorEl={anchor}
                onClose={() => setAnchor(null)}
                anchorOrigin={{ vertical: "bottom", horizontal: "right" }}
                transformOrigin={{ vertical: "top", horizontal: "right" }}
                slotProps={{
                    paper: {
                        role: "dialog",
                        "aria-label": label,
                        className:
                            "mt-1.5 w-88 max-w-full divide-y divide-stone-200",
                    },
                }}
            >
                {children}
            </Popover>
        </>
    );
}

export function MenuSection({
    title,
    children,
}: {
    title: string;
    children: ReactNode;
}) {
    return (
        <section className="px-4 py-3">
            <h2 className="mb-2 text-xs text-stone-500">{title}</h2>
            {children}
        </section>
    );
}

export function MenuSwitch({
    checked,
    onChange,
    children,
}: {
    checked: boolean;
    onChange: (checked: boolean) => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            role="switch"
            aria-checked={checked}
            onClick={() => onChange(!checked)}
            className="-mx-2 flex w-[calc(100%+1rem)] cursor-pointer items-center justify-between rounded px-2 py-0.5 text-left text-sm text-stone-700 hover:bg-stone-100"
        >
            {children}
            <Switch
                size="small"
                checked={checked}
                tabIndex={-1}
                aria-hidden
                sx={{ pointerEvents: "none" }}
            />
        </button>
    );
}
