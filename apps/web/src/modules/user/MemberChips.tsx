import type { ReactNode } from "react";
import { OrnateTag } from "#/components/OrnateTag";

interface MemberChipsProps {
    /**
     * Public-visible role names returned by the backend (already
     * filtered to exclude `admin` and `user`). See
     * `auth/permissions.rs::filter_public_roles`.
     */
    roles: string[];
}

const STAR = "M6 .8 7.3 4.7 11.2 6 7.3 7.3 6 11.2 4.7 7.3 .8 6 4.7 4.7Z";

function TierStar({ children }: { children: ReactNode }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 12 12"
            className="size-3 shrink-0"
            fill="currentColor"
            stroke="currentColor"
            strokeWidth="0.8"
            strokeLinejoin="round"
        >
            {children}
        </svg>
    );
}

/**
 * Per-role style. The ornament grows with the patronage hierarchy
 * (scholiast → benefactor → patron); `editor` is set apart in violet ink
 * with a quill and pilcrow, since it is an operational role, not a tier.
 */
const STYLES: Record<
    string,
    {
        label: string;
        tone: string;
        icon: ReactNode;
        double?: boolean;
        flourish?: "minor" | "grand";
        /** Trailing glyph after the label. */
        mark?: string;
    }
> = {
    editor: {
        label: "Editor",
        tone: "border-violet-800/35 bg-violet-50/60 text-violet-900 dark:border-violet-400/35 dark:bg-violet-950/40 dark:text-violet-300",
        icon: (
            <TierStar>
                <path
                    d="M11 1C6.4 1.4 3.6 4.4 2.7 8.9 4.2 6.3 6 4.5 8.6 3.2 6.8 4.9 5.3 6.8 4.3 9.3 7.8 8.6 10 5.6 11 1Z"
                    stroke="none"
                />
                <path d="M2.7 8.9 1.2 11" fill="none" />
            </TierStar>
        ),
        mark: "¶",
    },
    scholiast: {
        label: "Scholiast",
        tone: "border-teal-700/40 bg-teal-50/60 text-teal-800 dark:border-teal-400/35 dark:bg-teal-950/40 dark:text-teal-300",
        icon: (
            <TierStar>
                <path d={STAR} fill="none" />
            </TierStar>
        ),
    },
    scholiast_benefactor: {
        label: "Scholiast Benefactor",
        flourish: "minor",
        tone: "border-sky-300 bg-sky-50 text-sky-700",
        icon: (
            <TierStar>
                <path d={STAR} />
                <circle cx="6" cy="6" r="4.3" fill="none" strokeWidth="0.6" />
            </TierStar>
        ),
    },
    scholiast_patron: {
        label: "Scholiast Patron",
        tone: "border-amber-600/70 bg-linear-to-r from-amber-50 via-amber-200/70 to-amber-50 text-amber-800",
        double: true,
        flourish: "grand",
        icon: (
            <TierStar>
                <path d={STAR} />
                <path
                    d={STAR}
                    transform="rotate(45 6 6) translate(1.5 1.5) scale(.75)"
                    opacity="0.6"
                />
                <circle cx="6" cy="6" r="1.2" className="fill-amber-50" />
            </TierStar>
        ),
    },
};

export function MemberChips({ roles }: MemberChipsProps) {
    if (!roles || roles.length === 0) return null;
    return (
        <span className="inline-flex flex-wrap gap-1.5">
            {roles.map((role) => {
                const style = STYLES[role];
                if (!style) return null;
                return (
                    <OrnateTag
                        key={role}
                        tone={style.tone}
                        icon={style.icon}
                        double={style.double}
                        flourish={style.flourish}
                    >
                        {style.label}
                        {style.mark && (
                            <span aria-hidden="true" className="opacity-60">
                                {style.mark}
                            </span>
                        )}
                    </OrnateTag>
                );
            })}
        </span>
    );
}
