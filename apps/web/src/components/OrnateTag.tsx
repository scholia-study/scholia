import type { ReactNode } from "react";

interface OrnateTagProps {
    /** Border, background and text colour classes. */
    tone: string;
    children: ReactNode;
    /** Small ornament drawn in the text colour before the label. */
    icon?: ReactNode;
    /** Double-ruled frame. */
    double?: boolean;
    /**
     * Ornament past the frame, by rank. `minor`: a small curl at each side
     * and a faint shine. `grand`: the icon on both sides, full scroll ends
     * and a bright shine.
     */
    flourish?: "minor" | "grand";
}

/**
 * Small-caps tag with corner brackets on its frame, matching the ornament
 * of the article cards.
 */
export function OrnateTag({
    tone,
    children,
    icon,
    double,
    flourish,
}: OrnateTagProps) {
    return (
        <span
            className={`relative inline-flex items-center gap-1.5 px-2.5 py-px text-sm leading-snug tracking-wider whitespace-nowrap [font-variant-caps:all-small-caps] ${double ? "border-[3px] border-double" : "border"} ${flourish === "grand" ? "mx-5" : flourish === "minor" ? "mx-3" : ""} ${tone}`}
        >
            <TagCorner className="-top-px -left-px border-t border-l" />
            <TagCorner className="-top-px -right-px border-t border-r" />
            <TagCorner className="-bottom-px -left-px border-b border-l" />
            <TagCorner className="-bottom-px -right-px border-b border-r" />
            {flourish === "grand" && (
                <>
                    <ScrollCurl className="right-full mr-0.5" />
                    <ScrollCurl className="left-full ml-0.5 -scale-x-100" />
                    <Shine bright />
                </>
            )}
            {flourish === "minor" && (
                <>
                    <SideCurl className="right-full mr-0.5" />
                    <SideCurl className="left-full ml-0.5 -scale-x-100" />
                    <Shine />
                </>
            )}
            {icon}
            {children}
            {flourish === "grand" && icon}
        </span>
    );
}

function TagCorner({ className }: { className: string }) {
    return (
        <span
            aria-hidden="true"
            className={`pointer-events-none absolute size-2 border-current ${className}`}
        />
    );
}

/** A left-hand scroll end; the right-hand one mirrors it. */
function ScrollCurl({ className }: { className: string }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 18 14"
            className={`pointer-events-none absolute top-1/2 h-3.5 w-[18px] -translate-y-1/2 ${className}`}
            fill="none"
            stroke="currentColor"
            strokeWidth="1"
            strokeLinecap="round"
        >
            <path d="M18 7 H10 C6 7 4 5 5.5 3 C7 1.2 9.5 2.8 8 4.6" />
            <path d="M10 7 C6 7 4 9 5.5 11 C7 12.8 9.5 11.2 8 9.4" />
            <circle cx="1.8" cy="7" r="1" fill="currentColor" stroke="none" />
        </svg>
    );
}

/** A smaller left-hand side ornament: one curl off a short stem. */
function SideCurl({ className }: { className: string }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 12 10"
            className={`pointer-events-none absolute top-1/2 h-2.5 w-3 -translate-y-1/2 ${className}`}
            fill="none"
            stroke="currentColor"
            strokeWidth="1"
            strokeLinecap="round"
        >
            <path d="M12 5 H7 C4.5 5 3.5 3.5 4.5 2.3 C5.5 1.2 7 2.2 6 3.4" />
            <circle cx="1.6" cy="5" r="0.9" fill="currentColor" stroke="none" />
        </svg>
    );
}

function Shine({ bright }: { bright?: boolean }) {
    return (
        <span
            aria-hidden="true"
            className="pointer-events-none absolute inset-0 overflow-hidden motion-reduce:hidden"
        >
            <span
                className={`absolute inset-y-0 left-0 w-1/3 bg-linear-to-r from-transparent to-transparent ${bright ? "via-fixed-white/70 motion-safe:animate-gilt-shine dark:via-fixed-white/25" : "via-fixed-white/45 motion-safe:animate-soft-shine dark:via-fixed-white/15"}`}
            />
        </span>
    );
}
