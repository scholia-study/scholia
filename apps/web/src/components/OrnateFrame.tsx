import type { ReactElement } from "react";

type Corner = "leaf" | "laurel";

const CORNERS: Record<Corner, (props: { className: string }) => ReactElement> =
    {
        leaf: CornerFlourish,
        laurel: CornerLaurel,
    };

/**
 * The engraved inner frame of a card: a hairline rule inset from the edge
 * with an ornament in each corner. Place it first inside a `relative` card;
 * a `group` ancestor deepens it on hover. Each kind of card has its own
 * corner, so they read as a family without looking alike.
 */
export function OrnateFrame({ corner = "leaf" }: { corner?: Corner }) {
    const CornerPiece = CORNERS[corner];
    return (
        <>
            <span
                aria-hidden="true"
                className="pointer-events-none absolute inset-1.5 border border-stone-200 transition-colors group-hover:border-amber-800/30"
            />
            <CornerPiece className="top-1 left-1" />
            <CornerPiece className="top-1 right-1 -scale-x-100" />
            <CornerPiece className="bottom-1 left-1 -scale-y-100" />
            <CornerPiece className="bottom-1 right-1 -scale-100" />
        </>
    );
}

/** Top-left leaf-and-curl corner; the other corners mirror it. Its outer
 * edges sit on the frame line. */
function CornerFlourish({ className }: { className: string }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 32 32"
            className={`pointer-events-none absolute size-8 text-amber-800/55 transition-colors group-hover:text-amber-800/80 ${className}`}
            fill="none"
            stroke="currentColor"
            strokeWidth="1"
            strokeLinecap="round"
        >
            <path d="M2.5 30 V2.5 H30" strokeWidth="1.25" />
            <path d="M5.5 17 V5.5 H17" />
            <path d="M17 5.5 C23.5 5.5 26 9 23.5 11.5 C21.5 13.5 18.5 11.5 20 9.5 C20.8 8.5 22 9 21.8 10" />
            <path d="M5.5 17 C5.5 23.5 9 26 11.5 23.5 C13.5 21.5 11.5 18.5 9.5 20 C8.5 20.8 9 22 10 21.8" />
            <path
                d="M8.5 8.5 Q15.5 9.5 16.5 16.5 Q9.5 15.5 8.5 8.5 Z"
                fill="currentColor"
                fillOpacity="0.35"
            />
            <circle cx="19" cy="19" r="1.1" fill="currentColor" stroke="none" />
        </svg>
    );
}

/** Leaf pairs along a laurel sprig, from the corner outward. */
const LAUREL_LEAVES = [
    { at: 13, rx: 2.2 },
    { at: 18, rx: 1.9 },
    { at: 22.5, rx: 1.5 },
];

/** Top-left laurel corner: a ring with a sprig along each arm. */
function CornerLaurel({ className }: { className: string }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 32 32"
            className={`pointer-events-none absolute size-8 text-amber-800/55 transition-colors group-hover:text-amber-800/80 ${className}`}
            fill="none"
            stroke="currentColor"
            strokeWidth="1"
            strokeLinecap="round"
        >
            <path d="M2.5 30 V2.5 H30" strokeWidth="1.25" />
            <circle cx="7" cy="7" r="2.4" />
            <circle cx="7" cy="7" r="0.8" fill="currentColor" stroke="none" />
            <path d="M9.4 7 H26.5 M7 9.4 V26.5" strokeWidth="0.8" />
            <g fill="currentColor" fillOpacity="0.45" strokeWidth="0.6">
                {LAUREL_LEAVES.map(({ at, rx }) => (
                    <g key={at}>
                        <ellipse
                            cx={at}
                            cy={5.4}
                            rx={rx}
                            ry={0.8}
                            transform={`rotate(-25 ${at} 5.4)`}
                        />
                        <ellipse
                            cx={at}
                            cy={8.6}
                            rx={rx}
                            ry={0.8}
                            transform={`rotate(25 ${at} 8.6)`}
                        />
                        <ellipse
                            cx={5.4}
                            cy={at}
                            rx={0.8}
                            ry={rx}
                            transform={`rotate(-25 5.4 ${at})`}
                        />
                        <ellipse
                            cx={8.6}
                            cy={at}
                            rx={0.8}
                            ry={rx}
                            transform={`rotate(25 8.6 ${at})`}
                        />
                    </g>
                ))}
            </g>
        </svg>
    );
}
