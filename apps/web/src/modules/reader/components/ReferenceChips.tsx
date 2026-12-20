import { KIND_COLORS, KIND_LABELS, type ReferenceKind } from "../references";

const CHIP = "shrink-0 rounded px-1 py-0.5 text-[10px] uppercase tracking-wide";

/** Closeness (or Article) chip, in the kind's colour — the same colour as
 *  the kind's filter chip. */
export function KindChip({ kind }: { kind: ReferenceKind }) {
    return (
        <span
            className={`${CHIP} border`}
            style={{ color: KIND_COLORS[kind], borderColor: KIND_COLORS[kind] }}
        >
            {KIND_LABELS[kind]}
        </span>
    );
}

export function LanguageChip({
    language,
    title,
}: {
    language: string;
    title: string;
}) {
    return (
        <span
            className={`${CHIP} bg-indigo-50 font-medium text-indigo-700`}
            title={title}
        >
            {language}
        </span>
    );
}

export function OtherEditionChip({ title }: { title: string }) {
    return (
        <span
            className={`${CHIP} border border-stone-300 text-stone-500`}
            title={title}
        >
            other ed.
        </span>
    );
}

export function PendingChip() {
    return (
        <span className={`${CHIP} bg-amber-50 font-medium text-amber-700`}>
            Pending review
        </span>
    );
}
