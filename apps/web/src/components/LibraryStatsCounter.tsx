import { Tooltip } from "@mui/material";
import { useEffect, useRef, useState } from "react";
import type { LibraryStats } from "../api/model";
import { LaurelRule } from "./LaurelRule";
import { OrnateFrame } from "./OrnateFrame";

const COUNT_UP_MS = 4500;
/** The last few of each figure, ticked up one by one at the end. */
const FINAL_TICKS = 10;
const TICKS_START = 0.45;

const NUMBER_FORMAT = new Intl.NumberFormat("en");

/**
 * The library's size in three figures. They stand at zero until the stats
 * have loaded and the reader can see them, then count up.
 */
export function LibraryStatsCounter({
    stats,
}: {
    stats: LibraryStats | undefined;
}) {
    const ref = useRef<HTMLDivElement>(null);
    const progress = useCountUpProgress(ref, stats !== undefined);
    const entries = [
        {
            value: stats?.works,
            one: "work",
            many: "works",
            description:
                "Classic texts in the public domain, each structured and prepared to be accessible and easy to read.",
        },
        {
            value: stats?.sentences,
            one: "sentence",
            many: "sentences",
            description:
                "Every text, translations included, is divided into its exact sentences. Each can be quoted, annotated and linked on its own, for study in fine detail.",
        },
        {
            value: stats?.references,
            one: "reference",
            many: "references",
            description:
                "Links between passages across the hosted works, and from passages to modern commentary. Follow them to find what bears on your interests.",
        },
    ];

    return (
        <div
            ref={ref}
            className="flex justify-between text-xs text-stone-400 mt-4 pt-4 border-t border-stone-200"
        >
            {entries.map(({ value, one, many, description }) => {
                const label = value === 1 ? one : many;
                return (
                    <Tooltip
                        key={many}
                        title={
                            <StatCard
                                heading={many}
                                description={description}
                            />
                        }
                        describeChild
                        placement="top"
                        slotProps={{
                            tooltip: {
                                sx: {
                                    p: 0,
                                    maxWidth: "none",
                                    bgcolor: "transparent",
                                    fontFamily: "inherit",
                                },
                            },
                        }}
                        enterTouchDelay={0}
                        leaveTouchDelay={6000}
                    >
                        <button
                            type="button"
                            className="flex cursor-help flex-col items-center"
                        >
                            {value !== undefined && (
                                <span className="sr-only">
                                    {NUMBER_FORMAT.format(value)} {label}
                                </span>
                            )}
                            <span
                                aria-hidden
                                className="text-sm text-stone-500 tabular-nums"
                            >
                                {NUMBER_FORMAT.format(
                                    countAt(value ?? 0, progress),
                                )}
                            </span>
                            <span aria-hidden>{label}</span>
                        </button>
                    </Tooltip>
                );
            })}
        </div>
    );
}

function StatCard({
    heading,
    description,
}: {
    heading: string;
    description: string;
}) {
    return (
        <div className="relative w-72 bg-white px-8 pt-7 pb-8 text-center font-normal shadow-[0_10px_24px_-10px_rgba(28,25,23,0.45)]">
            <OrnateFrame />
            <p className="text-sm font-semibold tracking-widest text-stone-700 uppercase">
                {heading}
            </p>
            <LaurelRule className="my-1" />
            <p className="text-sm leading-relaxed text-balance text-stone-600">
                {description}
            </p>
        </div>
    );
}

/**
 * The bulk rushes up and settles while the ticks are already starting, so the
 * count never stalls in between. Easing the whole figure instead would still
 * move a large one by hundreds in its last moments.
 */
function countAt(value: number, progress: number) {
    const ticks = Math.min(value, FINAL_TICKS);
    const bulk = easeOut(progress / (TICKS_START + 0.1), 3);
    const ticked = easeOut((progress - TICKS_START) / (1 - TICKS_START), 2);
    return Math.round((value - ticks) * bulk + ticks * ticked);
}

function easeOut(t: number, power: number) {
    return 1 - (1 - Math.min(Math.max(t, 0), 1)) ** power;
}

/** Runs 0 to 1 at an even pace once ready and in view. */
function useCountUpProgress(
    ref: React.RefObject<HTMLElement | null>,
    isReady: boolean,
) {
    const [progress, setProgress] = useState(0);

    useEffect(() => {
        const element = ref.current;
        if (!element || !isReady) return;
        if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
            setProgress(1);
            return;
        }

        let frame = 0;
        const observer = new IntersectionObserver(([entry]) => {
            if (!entry?.isIntersecting) return;
            observer.disconnect();
            const start = performance.now();
            const step = (now: number) => {
                const t = Math.min(Math.max((now - start) / COUNT_UP_MS, 0), 1);
                setProgress(t);
                if (t < 1) frame = requestAnimationFrame(step);
            };
            frame = requestAnimationFrame(step);
        });
        observer.observe(element);
        return () => {
            observer.disconnect();
            cancelAnimationFrame(frame);
        };
    }, [ref, isReady]);

    return progress;
}
