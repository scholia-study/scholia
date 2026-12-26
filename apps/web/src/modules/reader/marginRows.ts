import { type RefObject, useLayoutEffect } from "react";
import type { MarginSide } from "./markerPlacement";

const GAP_PX = 6;

/**
 * Marks are placed by CSS on the line their word falls on, and only the
 * browser knows which words share a line. Those that do are spread out here,
 * side by side in reading order.
 */
function arrange(container: Element) {
    const marks = Array.from(
        container.querySelectorAll<HTMLElement>("[data-margin-mark]"),
    )
        .filter((el) => el.offsetParent === container)
        .map((el) => ({
            el,
            side: el.dataset.marginMark as MarginSide,
            top: el.offsetTop,
            width: el.offsetWidth,
            height: el.offsetHeight,
        }));

    for (const side of ["left", "right"] as const) {
        // The mark nearest the text comes first, then outward.
        const outward = marks.filter((m) => m.side === side);
        if (side === "left") outward.reverse();
        let shift = 0;
        outward.forEach((mark, i) => {
            const inner = outward[i - 1];
            const sameLine =
                inner && Math.abs(inner.top - mark.top) < mark.height / 2;
            shift = sameLine ? shift + inner.width + GAP_PX : 0;
            const x = side === "left" ? -shift : shift;
            mark.el.style.translate = shift ? `${x}px` : "";
        });
    }
}

const pending = new Set<Element>();

/** Once per container, after the commit and before the paint. */
function scheduleArrange(container: Element) {
    if (pending.size === 0) {
        queueMicrotask(() => {
            const containers = [...pending];
            pending.clear();
            containers.forEach(arrange);
        });
    }
    pending.add(container);
}

const watched = new Map<Element, { observer: ResizeObserver; marks: number }>();

function watch(container: Element): () => void {
    let entry = watched.get(container);
    if (!entry) {
        const observer = new ResizeObserver(() => arrange(container));
        observer.observe(container);
        entry = { observer, marks: 0 };
        watched.set(container, entry);
    }
    entry.marks++;
    return () => {
        entry.marks--;
        if (entry.marks === 0) {
            entry.observer.disconnect();
            watched.delete(container);
        } else {
            scheduleArrange(container);
        }
    };
}

export function useMarginRow(ref: RefObject<HTMLElement | null>) {
    useLayoutEffect(() => {
        const container = ref.current?.offsetParent;
        if (container) return watch(container);
    }, [ref]);

    useLayoutEffect(() => {
        const container = ref.current?.offsetParent;
        if (container) scheduleArrange(container);
    });
}
