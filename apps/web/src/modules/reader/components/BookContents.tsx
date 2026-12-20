import { Link } from "@tanstack/react-router";
import parse from "html-react-parser";
import { useMemo, useState } from "react";
import type { TocNodeResponse } from "../../../api/model";
import { collectCollapsibleSlugs, seedExpanded } from "./PanelToc";

/**
 * The book's own contents page, set like the front matter of a printed
 * edition. Top-level divisions with children read as part headings; below
 * them, entries fold open and closed. The reader's sidebar keeps the compact
 * PanelToc.
 */
export function BookContents({
    toc,
    bookSlug,
}: {
    toc: TocNodeResponse[];
    bookSlug: string;
}) {
    // Part headings never fold, so only what lies beneath them counts.
    const collapsibleSlugs = useMemo(
        () => collectCollapsibleSlugs(toc.flatMap((node) => node.children)),
        [toc],
    );
    const [expanded, setExpanded] = useState(() => seedExpanded(toc));
    const toggle = (slug: string) =>
        setExpanded((prev) => {
            const next = new Set(prev);
            if (next.has(slug)) next.delete(slug);
            else next.add(slug);
            return next;
        });
    const allExpanded = collapsibleSlugs.every((slug) => expanded.has(slug));

    return (
        <nav aria-label="Contents">
            <div className="mb-6 flex items-center justify-center gap-3">
                <Ornament side="left" />
                <h2 className="text-xs tracking-[0.3em] text-stone-500 uppercase">
                    Contents
                </h2>
                <Ornament side="right" />
            </div>
            {collapsibleSlugs.length > 0 && (
                <div className="mb-4 flex justify-end">
                    <button
                        type="button"
                        onClick={() =>
                            setExpanded(
                                allExpanded
                                    ? new Set()
                                    : new Set(collapsibleSlugs),
                            )
                        }
                        className="cursor-pointer text-[11px] tracking-[0.2em] text-stone-400 uppercase transition-colors hover:text-stone-900"
                    >
                        {allExpanded ? "Collapse all" : "Expand all"}
                    </button>
                </div>
            )}
            <ul className="space-y-1">
                {toc.map((node) =>
                    node.children.length > 0 ? (
                        <PartHeading
                            key={node.id}
                            node={node}
                            level={0}
                            bookSlug={bookSlug}
                            expanded={expanded}
                            onToggle={toggle}
                        />
                    ) : (
                        <Entry
                            key={node.id}
                            node={node}
                            level={0}
                            bookSlug={bookSlug}
                            expanded={expanded}
                            onToggle={toggle}
                        />
                    ),
                )}
            </ul>
            <Tailpiece />
        </nav>
    );
}

interface EntryProps {
    node: TocNodeResponse;
    /** Nesting below the top of the book, which `depth` does not give: it counts from the book's root. */
    level: number;
    bookSlug: string;
    expanded: Set<string>;
    onToggle: (slug: string) => void;
}

function PartHeading({
    node,
    level,
    bookSlug,
    expanded,
    onToggle,
}: EntryProps) {
    return (
        <li className="pt-8 first:pt-0">
            <div className="mb-3 flex items-center gap-4">
                <Label
                    node={node}
                    bookSlug={bookSlug}
                    className="text-lg font-semibold text-stone-900"
                />
                <span aria-hidden className="h-px flex-1 bg-stone-300" />
                <svg
                    aria-hidden="true"
                    viewBox="0 0 8 8"
                    className="-ml-3 size-1.5 shrink-0 text-[#8f5d2c]/70"
                >
                    <path d="M4 0 L8 4 L4 8 L0 4 Z" fill="currentColor" />
                </svg>
            </div>
            <Children
                node={node}
                level={level}
                bookSlug={bookSlug}
                expanded={expanded}
                onToggle={onToggle}
                isOpen
            />
        </li>
    );
}

function Entry({ node, level, bookSlug, expanded, onToggle }: EntryProps) {
    const hasChildren = node.children.length > 0;
    const isOpen = expanded.has(node.slug);
    const isMajor = level <= 1;
    return (
        <li>
            <div className="group/entry flex items-baseline gap-2 py-1">
                {hasChildren ? (
                    <button
                        type="button"
                        aria-expanded={isOpen}
                        aria-label={isOpen ? "Collapse" : "Expand"}
                        onClick={() => onToggle(node.slug)}
                        className="flex size-4 shrink-0 cursor-pointer items-center justify-center self-center text-stone-400 transition-colors hover:text-[#8f5d2c]"
                    >
                        <Chevron isOpen={isOpen} />
                    </button>
                ) : (
                    <Lozenge />
                )}
                <Label
                    node={node}
                    bookSlug={bookSlug}
                    onToggle={
                        hasChildren ? () => onToggle(node.slug) : undefined
                    }
                    className={
                        isMajor
                            ? "text-[17px] text-stone-800"
                            : "text-[15px] text-stone-600"
                    }
                />
            </div>
            {hasChildren && (
                <Children
                    node={node}
                    level={level}
                    bookSlug={bookSlug}
                    expanded={expanded}
                    onToggle={onToggle}
                    isOpen={isOpen}
                    isRuled
                />
            )}
        </li>
    );
}

/** Folds by animating the grid row, so opening slides rather than jumps. */
function Children({
    node,
    level,
    bookSlug,
    expanded,
    onToggle,
    isOpen,
    isRuled = false,
}: EntryProps & { isOpen: boolean; isRuled?: boolean }) {
    return (
        <div
            inert={!isOpen}
            className={`grid transition-[grid-template-rows,opacity] duration-300 ease-out motion-reduce:transition-none ${
                isOpen
                    ? "grid-rows-[1fr] opacity-100"
                    : "grid-rows-[0fr] opacity-0"
            }`}
        >
            <ul
                className={`min-h-0 overflow-hidden ${
                    isRuled ? "ml-2 border-l border-stone-200 pl-4" : ""
                }`}
            >
                {node.children.map((child) => (
                    <Entry
                        key={child.id}
                        node={child}
                        level={level + 1}
                        bookSlug={bookSlug}
                        expanded={expanded}
                        onToggle={onToggle}
                    />
                ))}
            </ul>
        </div>
    );
}

function Label({
    node,
    bookSlug,
    onToggle,
    className,
}: {
    node: TocNodeResponse;
    bookSlug: string;
    onToggle?: () => void;
    className: string;
}) {
    const text = node.label_html ? parse(node.label_html) : node.label;
    if (node.has_content) {
        return (
            <Link
                to="/books/$bookSlug/$nodeSlug"
                params={{ bookSlug, nodeSlug: node.slug }}
                className={`${className} decoration-[#8f5d2c]/60 underline-offset-4 transition-colors hover:text-stone-950 hover:underline`}
            >
                {text}
            </Link>
        );
    }
    if (onToggle) {
        return (
            <button
                type="button"
                onClick={onToggle}
                className={`${className} cursor-pointer text-left`}
            >
                {text}
            </button>
        );
    }
    return <span className={className}>{text}</span>;
}

function Chevron({ isOpen }: { isOpen: boolean }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 8 8"
            className={`size-2 transition-transform duration-300 motion-reduce:transition-none ${
                isOpen ? "rotate-90" : ""
            }`}
        >
            <path
                d="M2 1 L6 4 L2 7"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.2"
            />
        </svg>
    );
}

function Lozenge() {
    return (
        <span className="flex size-4 shrink-0 items-center justify-center self-center">
            <svg
                aria-hidden="true"
                viewBox="0 0 8 8"
                className="size-1.5 text-stone-300 transition-colors group-hover/entry:text-[#8f5d2c]"
            >
                <path d="M4 0 L8 4 L4 8 L0 4 Z" fill="currentColor" />
            </svg>
        </span>
    );
}

/** A lozenge trailing a tapering hairline, as on an engraved title page. */
export function Ornament({ side }: { side: "left" | "right" }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 40 8"
            preserveAspectRatio="none"
            className={`h-2 w-12 text-[#8f5d2c]/70 ${side === "left" ? "-scale-x-100" : ""}`}
        >
            <path d="M1 4 L5 1 L9 4 L5 7 Z" fill="currentColor" />
            <path d="M9 3.3 L40 4 L9 4.7 Z" fill="currentColor" />
        </svg>
    );
}

/**
 * A printer's headpiece: a lozenge between two curling scrolls, each running
 * out into a tapering hairline.
 */
export function Headpiece() {
    return (
        <div className="flex justify-center">
            <svg
                aria-hidden="true"
                viewBox="0 0 160 24"
                className="h-7 w-48 text-[#8f5d2c]/75"
            >
                <Scroll />
                <g transform="translate(160 0) scale(-1 1)">
                    <Scroll />
                </g>
                <path d="M80 6 L85 12 L80 18 L75 12 Z" fill="currentColor" />
                <circle cx="80" cy="2.5" r="1.2" fill="currentColor" />
                <circle cx="80" cy="21.5" r="1.2" fill="currentColor" />
            </svg>
        </div>
    );
}

function Scroll() {
    return (
        <>
            <path
                d="M72 12 C 66 12, 64 5, 58 5 C 52 5, 51 13, 56 14 C 60 15, 61 10, 58 9.5"
                fill="none"
                stroke="currentColor"
                strokeWidth="1"
                strokeLinecap="round"
            />
            <path d="M52 11.6 L4 12 L52 12.4 Z" fill="currentColor" />
            <circle cx="3" cy="12" r="1.2" fill="currentColor" />
        </>
    );
}

/** Three lozenges set as an asterism, closing the contents as a printer would. */
function Tailpiece() {
    return (
        <div className="mt-16 flex justify-center">
            <svg
                aria-hidden="true"
                viewBox="0 0 24 20"
                className="h-5 w-6 text-[#8f5d2c]/70"
            >
                <path d="M12 1 L15 5 L12 9 L9 5 Z" fill="currentColor" />
                <path d="M6 11 L9 15 L6 19 L3 15 Z" fill="currentColor" />
                <path d="M18 11 L21 15 L18 19 L15 15 Z" fill="currentColor" />
            </svg>
        </div>
    );
}
