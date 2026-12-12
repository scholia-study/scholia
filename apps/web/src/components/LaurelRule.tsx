/** Leaf pairs along each sprig, from the centre ring outward. */
const LEAVES = [
    { at: 7, rx: 2.6 },
    { at: 12.5, rx: 2.3 },
    { at: 17.5, rx: 1.9 },
    { at: 22, rx: 1.5 },
];

/**
 * A section divider: two laurel sprigs meeting at a ring, between hairline
 * rules. The collegium counterpart of the card's laurel corners.
 */
export function LaurelRule({ className = "" }: { className?: string }) {
    return (
        <div
            aria-hidden="true"
            className={`flex items-center gap-3 text-amber-800/55 ${className}`}
        >
            <span className="h-px flex-1 bg-linear-to-l from-current to-transparent opacity-60" />
            <svg
                aria-hidden="true"
                viewBox="-28 -8 56 16"
                className="h-8 w-28 shrink-0"
                fill="none"
                stroke="currentColor"
                strokeWidth="0.8"
                strokeLinecap="round"
            >
                <circle r="2.4" strokeWidth="1" />
                <circle r="0.8" fill="currentColor" stroke="none" />
                <path d="M2.4 0 H26 M-2.4 0 H-26" />
                <g fill="currentColor" fillOpacity="0.45" strokeWidth="0.6">
                    {LEAVES.flatMap(({ at, rx }) =>
                        [at, -at].map((x) => (
                            <g key={x}>
                                <ellipse
                                    cx={x}
                                    cy={-1.6}
                                    rx={rx}
                                    ry={0.8}
                                    transform={`rotate(${x > 0 ? -25 : 25} ${x} -1.6)`}
                                />
                                <ellipse
                                    cx={x}
                                    cy={1.6}
                                    rx={rx}
                                    ry={0.8}
                                    transform={`rotate(${x > 0 ? 25 : -25} ${x} 1.6)`}
                                />
                            </g>
                        )),
                    )}
                </g>
            </svg>
            <span className="h-px flex-1 bg-linear-to-r from-current to-transparent opacity-60" />
        </div>
    );
}
