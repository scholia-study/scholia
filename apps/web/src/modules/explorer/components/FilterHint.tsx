import type { Era } from "../../../genre";
import { ERA_LABELS } from "../../library";

/** Stands in the empty corner of the full chart until a filter is set. */
export function FilterHint({
    eras,
    onChoose,
}: {
    eras: Era[];
    onChoose: (era: Era) => void;
}) {
    return (
        <aside className="absolute top-10 left-28 w-96 rounded border border-stone-200 bg-white p-5 text-sm text-stone-600 shadow-sm">
            <h2 className="mb-1.5 text-base font-bold text-stone-900">
                Looking for something specific?
            </h2>
            <p className="leading-relaxed">
                There is more here than fits on one screen. Use Filters at the
                top right to find a work, an author or a genre, or start with a
                period:
            </p>
            <div className="mt-3 flex flex-wrap gap-1.5">
                {eras.map((era) => (
                    <button
                        key={era}
                        type="button"
                        onClick={() => onChoose(era)}
                        className="cursor-pointer rounded-full border border-stone-300 px-2.5 py-0.5 text-xs text-stone-600 transition-colors hover:border-stone-500 hover:text-stone-900"
                    >
                        {ERA_LABELS[era]}
                    </button>
                ))}
            </div>
        </aside>
    );
}
