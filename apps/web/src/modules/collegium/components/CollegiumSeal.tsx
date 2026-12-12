import { sealInitial } from "../sealInitial";

/** A round seal bearing the collegium's initial, like a society's stamp. */
export function CollegiumSeal({
    name,
    large,
}: {
    name: string;
    large?: boolean;
}) {
    return (
        <span
            aria-hidden="true"
            className={`relative flex shrink-0 items-center justify-center rounded-full border-double border-amber-800/45 bg-amber-50 font-semibold ${large ? "size-16 border-4 text-3xl" : "size-12 border-[3px] text-xl"} text-amber-900 transition-colors group-hover:border-amber-800/70`}
        >
            <span className="absolute inset-1 rounded-full border border-dotted border-amber-800/30" />
            {sealInitial(name)}
        </span>
    );
}
