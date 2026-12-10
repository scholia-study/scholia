import type { PageMarkerResponse } from "../../api/model";

/** A page marker in its system's citation form ("AA IV 421", "GW 9, 120").
 *  Node placeholders are dropped — the reader already shows the node — and a
 *  template that names no system once they are gone ("{parent} {ref}") falls
 *  back to the system label ("Verse 12"). */
export function markerCitation(
    pm: Pick<
        PageMarkerResponse,
        "system_label" | "cite_template" | "ref_value"
    >,
): string {
    const systemPart = (pm.cite_template ?? "")
        .replace(/\{(self|parent)\}\s*(·\s*)?/g, "")
        .trim();
    if (!systemPart.replace("{ref}", "").trim()) {
        return `${pm.system_label} ${pm.ref_value}`;
    }
    return systemPart.replaceAll("{ref}", pm.ref_value);
}
