import type { ResourceType } from "../../api/model";

export const KINDS: { type: ResourceType; label: string; color: string }[] = [
    {
        type: "verbatim",
        label: "Verbatim",
        color: "var(--color-kind-verbatim)",
    },
    {
        type: "paraphrase",
        label: "Paraphrase",
        color: "var(--color-kind-paraphrase)",
    },
    {
        type: "allusion",
        label: "Allusion",
        color: "var(--color-kind-allusion)",
    },
];
