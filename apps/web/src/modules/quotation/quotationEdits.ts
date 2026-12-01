/** Quotation trimming: an overlay of bracketed edits (omissions,
 *  alterations, insertions) applied to an embed's sentence HTML at render
 *  time. The stored quotation and its cited range are never touched. */

export type QuotationLayer = "translation" | "source";

export interface EditPoint {
    sid: string;
    offset: number;
}

export interface QuotationEdit {
    layer: QuotationLayer;
    from: EditPoint;
    to: EditPoint;
    /** Passage text from..to when the edit was made. */
    exact: string;
    /** Bracket contents; empty = omission. */
    text: string;
    /** Insertions only: passage text ending at the insertion point. */
    context?: string;
}

export interface PassageSentence {
    id: string;
    html: string;
}

export const OMISSION_MARKER = "[...]";
export const INSERTION_CONTEXT_LENGTH = 24;
const EDITS_VERSION = 1;

function toBase64Url(text: string): string {
    const bytes = new TextEncoder().encode(text);
    let binary = "";
    for (const b of bytes) binary += String.fromCharCode(b);
    return btoa(binary)
        .replace(/\+/g, "-")
        .replace(/\//g, "_")
        .replace(/=+$/, "");
}

function fromBase64Url(encoded: string): string {
    const b64 = encoded.replace(/-/g, "+").replace(/_/g, "/");
    const binary = atob(b64 + "=".repeat((4 - (b64.length % 4)) % 4));
    const bytes = Uint8Array.from(binary, (c) => c.charCodeAt(0));
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
}

/** `undefined` for no edits, so the directive drops the attribute. */
export function encodeEdits(edits: QuotationEdit[]): string | undefined {
    if (edits.length === 0) return undefined;
    return toBase64Url(JSON.stringify({ v: EDITS_VERSION, e: edits }));
}

function isPoint(p: unknown): p is EditPoint {
    const point = p as EditPoint;
    return (
        typeof point?.sid === "string" &&
        Number.isInteger(point.offset) &&
        point.offset >= 0
    );
}

function isEdit(e: unknown): e is QuotationEdit {
    const edit = e as QuotationEdit;
    return (
        (edit?.layer === "translation" || edit?.layer === "source") &&
        isPoint(edit.from) &&
        isPoint(edit.to) &&
        typeof edit.exact === "string" &&
        typeof edit.text === "string" &&
        (edit.context === undefined || typeof edit.context === "string")
    );
}

/** `[]` when the attribute is absent, `null` when it can't be read —
 *  which renders untrimmed like any other failure. */
export function decodeEdits(
    attr: string | null | undefined,
): QuotationEdit[] | null {
    if (!attr) return [];
    try {
        const parsed = JSON.parse(fromBase64Url(attr));
        if (parsed?.v !== EDITS_VERSION || !Array.isArray(parsed.e)) {
            return null;
        }
        return parsed.e.every(isEdit) ? parsed.e : null;
    } catch {
        return null;
    }
}

type Token =
    | { kind: "text"; raw: string }
    | { kind: "tag"; raw: string; name: string; closing: boolean };

function tokenize(html: string): Token[] {
    const tokens: Token[] = [];
    for (const m of html.matchAll(/<[^>]*>|[^<]+/g)) {
        const raw = m[0];
        if (raw.startsWith("<")) {
            const tag = /^<\s*(\/)?\s*([a-zA-Z0-9]+)/.exec(raw);
            tokens.push({
                kind: "tag",
                raw,
                name: tag?.[2]?.toLowerCase() ?? "",
                closing: !!tag?.[1],
            });
        } else {
            tokens.push({ kind: "text", raw });
        }
    }
    return tokens;
}

const NAMED_ENTITIES: Record<string, string> = {
    amp: "&",
    lt: "<",
    gt: ">",
    quot: '"',
    apos: "'",
    nbsp: " ",
};

function decodeEntity(entity: string): string {
    const body = entity.slice(1, -1);
    if (body.startsWith("#x") || body.startsWith("#X")) {
        return String.fromCodePoint(Number.parseInt(body.slice(2), 16));
    }
    if (body.startsWith("#")) {
        return String.fromCodePoint(Number.parseInt(body.slice(1), 10));
    }
    return NAMED_ENTITIES[body] ?? entity;
}

interface TextUnit {
    raw: string;
    text: string;
}

/** A text token split into units that each decode to one character (or
 *  one surrogate pair), so offsets map back onto raw HTML. */
function textUnits(raw: string): TextUnit[] {
    const units: TextUnit[] = [];
    for (const m of raw.matchAll(/&#?[a-zA-Z0-9]+;|[\s\S]/gu)) {
        const unitRaw = m[0];
        units.push({
            raw: unitRaw,
            text: unitRaw.length > 1 ? decodeEntity(unitRaw) : unitRaw,
        });
    }
    return units;
}

/** Text content of sentence HTML without `<sup>` footnote markers. */
export function plainText(html: string): string {
    let text = "";
    let supDepth = 0;
    for (const token of tokenize(html)) {
        if (token.kind === "tag") {
            if (token.name === "sup") supDepth += token.closing ? -1 : 1;
            continue;
        }
        if (supDepth > 0) continue;
        for (const unit of textUnits(token.raw)) text += unit.text;
    }
    return text;
}

interface Passage {
    text: string;
    starts: number[];
    lengths: number[];
    indexBySid: Map<string, number>;
}

/** Sentences' plain texts joined with `\n`. */
function buildPassage(sentences: PassageSentence[]): Passage {
    const starts: number[] = [];
    const lengths: number[] = [];
    const indexBySid = new Map<string, number>();
    let text = "";
    sentences.forEach((s, i) => {
        if (i > 0) text += "\n";
        const plain = plainText(s.html);
        starts.push(text.length);
        lengths.push(plain.length);
        indexBySid.set(s.id, i);
        text += plain;
    });
    return { text, starts, lengths, indexBySid };
}

export function passageText(sentences: PassageSentence[]): string {
    return buildPassage(sentences).text;
}

function globalOffset(passage: Passage, point: EditPoint): number | null {
    const i = passage.indexBySid.get(point.sid);
    if (i === undefined || point.offset > passage.lengths[i]) return null;
    return passage.starts[i] + point.offset;
}

function uniqueIndex(haystack: string, needle: string): number | null {
    const first = haystack.indexOf(needle);
    if (first < 0 || haystack.indexOf(needle, first + 1) >= 0) return null;
    return first;
}

interface ResolvedEdit {
    index: number;
    from: number;
    to: number;
    text: string;
}

function resolveEdit(
    passage: Passage,
    edit: QuotationEdit,
): ResolvedEdit | null {
    const from = globalOffset(passage, edit.from);
    const to = globalOffset(passage, edit.to);
    const isInsertion = edit.exact === "";
    if (isInsertion) {
        if (edit.text === "") return null;
        const context = edit.context ?? "";
        if (from !== null && from === to) {
            if (
                passage.text.slice(0, from).endsWith(context) &&
                (context || from === 0)
            ) {
                return { index: -1, from, to: from, text: edit.text };
            }
        }
        if (!context) return null;
        const at = uniqueIndex(passage.text, context);
        if (at === null) return null;
        const point = at + context.length;
        return { index: -1, from: point, to: point, text: edit.text };
    }
    if (from !== null && to !== null && from < to) {
        if (passage.text.slice(from, to) === edit.exact) {
            return { index: -1, from, to, text: edit.text };
        }
    }
    const at = uniqueIndex(passage.text, edit.exact);
    if (at === null) return null;
    return { index: -1, from: at, to: at + edit.exact.length, text: edit.text };
}

/** Resolve every edit and reject overlaps; `null` = the layer
 *  renders untrimmed. Insertions may touch a span's edges. */
function resolveAll(
    passage: Passage,
    edits: QuotationEdit[],
): ResolvedEdit[] | null {
    const resolved: ResolvedEdit[] = [];
    for (const [index, edit] of edits.entries()) {
        const r = resolveEdit(passage, edit);
        if (!r) return null;
        resolved.push({ ...r, index });
    }
    resolved.sort((a, b) => a.from - b.from || a.to - b.to);
    for (let i = 1; i < resolved.length; i++) {
        const prev = resolved[i - 1];
        const cur = resolved[i];
        const touching = cur.from === prev.to;
        const bothInsertions = prev.from === prev.to && cur.from === cur.to;
        if (
            cur.from < prev.to ||
            (touching && bothInsertions && cur.from === prev.from)
        ) {
            return null;
        }
    }
    return resolved;
}

const isSeamSpace = (c: string | undefined) =>
    c !== undefined && c !== "\n" && /\s/.test(c);

interface NormalizedEdit {
    index: number;
    from: number;
    to: number;
    /** Bracket text without seam spaces, for the editor preview. */
    marker: string;
    /** What the final render puts in place of from..to. */
    replacement: string;
}

/** Seam rules applied in passage-text space. */
function normalize(text: string, edit: ResolvedEdit): NormalizedEdit {
    const isOmission = edit.text === "";
    const marker = isOmission ? OMISSION_MARKER : `[${edit.text}]`;
    let { from, to } = edit;
    if (!isOmission && from < to) {
        return { index: edit.index, from, to, marker, replacement: marker };
    }
    while (isSeamSpace(text[from - 1])) from--;
    while (isSeamSpace(text[to])) to++;
    if (
        isOmission &&
        text[from - 1] === "," &&
        (to === text.length || /[.;:!?\n]/.test(text[to]))
    ) {
        from--;
    }
    const before = text[from - 1];
    const after = text[to];
    const spaceBefore = from > 0 && before !== "\n" && before !== "(";
    const spaceAfter =
        to < text.length && after !== "\n" && !/[.,;:!?)]/.test(after);
    return {
        index: edit.index,
        from,
        to,
        marker,
        replacement: `${spaceBefore ? " " : ""}${marker}${spaceAfter ? " " : ""}`,
    };
}

function escapeHtml(text: string): string {
    return text
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;");
}

type RenderStyle = "final" | "preview";

/** Rebuild one sentence's HTML with the edits applied. `start` is the
 *  sentence's global offset in the passage text. */
function renderSentence(
    html: string,
    start: number,
    length: number,
    edits: NormalizedEdit[],
    anchors: Map<number, number>,
    style: RenderStyle,
): string {
    const end = start + length;
    const emitted = new Set<number>();
    const anchor = (e: NormalizedEdit) => anchors.get(e.index) ?? e.from;
    const ownReplacements = edits.filter(
        (e) => anchor(e) >= start && anchor(e) <= end,
    );
    const covering = (pos: number) =>
        edits.find((e) => e.from <= pos && pos < e.to);
    const supRemovedBy = (pos: number) =>
        edits.find((e) => e.from < pos && pos <= e.to);

    let out = "";
    let keptText = false;
    let openDel: number | null = null;
    const closeDel = () => {
        if (openDel !== null) out += "</del>";
        openDel = null;
    };
    const flushAt = (pos: number) => {
        for (const e of ownReplacements) {
            if (anchor(e) !== pos || emitted.has(e.index)) continue;
            emitted.add(e.index);
            closeDel();
            out +=
                style === "preview"
                    ? `<ins data-edit="${e.index}">${escapeHtml(e.marker)}</ins>`
                    : escapeHtml(e.replacement);
        }
    };

    const tokens = tokenize(html);
    let pos = start;
    for (let i = 0; i < tokens.length; i++) {
        const token = tokens[i];
        if (token.kind === "tag") {
            if (token.name === "sup" && !token.closing) {
                let sup = token.raw;
                while (++i < tokens.length) {
                    const t = tokens[i];
                    sup += t.raw;
                    if (t.kind === "tag" && t.name === "sup" && t.closing)
                        break;
                }
                closeDel();
                const remover = supRemovedBy(pos);
                if (!remover) out += sup;
                else if (style === "preview") {
                    out += `<del data-edit="${remover.index}">${sup}</del>`;
                }
                continue;
            }
            closeDel();
            if (!token.closing) flushAt(pos);
            out += token.raw;
            continue;
        }
        for (const unit of textUnits(token.raw)) {
            flushAt(pos);
            const cut = covering(pos);
            if (!cut) {
                closeDel();
                out += unit.raw;
                keptText = true;
            } else if (style === "preview") {
                if (openDel !== cut.index) {
                    closeDel();
                    out += `<del data-edit="${cut.index}">`;
                    openDel = cut.index;
                }
                out += unit.raw;
            }
            pos += unit.text.length;
        }
    }
    closeDel();
    flushAt(pos);
    if (style === "final" && !keptText && ownReplacements.length === 0)
        return "";
    return out;
}

export interface TrimResult {
    /** Per input sentence; "" = wholly cut. */
    htmls: string[];
    /** Edits existed but could not all be applied. */
    failed: boolean;
}

/** Apply one layer's edits to its sentences. On any failure the layer
 *  comes back untrimmed. `preview` keeps cut text visible as `<del>` and
 *  brackets as `<ins>`, tagged `data-edit` with the edit's index. */
export function applyEdits(
    sentences: PassageSentence[],
    edits: QuotationEdit[],
    style: RenderStyle = "final",
): TrimResult {
    const untrimmed = sentences.map((s) => s.html);
    if (edits.length === 0) return { htmls: untrimmed, failed: false };
    const passage = buildPassage(sentences);
    const resolved = resolveAll(passage, edits);
    if (!resolved) return { htmls: untrimmed, failed: true };

    const normalized = resolved.map((r) => normalize(passage.text, r));
    for (let i = 1; i < normalized.length; i++) {
        const cur = normalized[i];
        cur.from = Math.max(cur.from, normalized[i - 1].to);
        cur.to = Math.max(cur.to, cur.from);
    }
    const anchors = bracketAnchors(passage, normalized, style);
    return {
        htmls: sentences.map((s, i) =>
            renderSentence(
                s.html,
                passage.starts[i],
                passage.lengths[i],
                normalized,
                anchors,
                style,
            ),
        ),
        failed: false,
    };
}

/** Where each bracket is emitted, as a passage offset. Preview puts it
 *  after the struck text. The final render puts it at the span start,
 *  unless that sentence is wholly cut: then it moves to where the span
 *  ends in the next sentence that keeps text, or else to the end of the
 *  last sentence before it that keeps text, so the cut sentence (and a cut speech's speaker
 *  label) disappears. */
function bracketAnchors(
    passage: Passage,
    edits: NormalizedEdit[],
    style: RenderStyle,
): Map<number, number> {
    const anchors = new Map<number, number>();
    const sentenceAt = (pos: number) =>
        passage.starts.findIndex(
            (s, i) => pos >= s && pos <= s + passage.lengths[i],
        );
    const keepsText = passage.starts.map((s, i) => {
        const end = s + passage.lengths[i];
        let pos = s;
        for (const e of edits) {
            if (e.to <= pos || e.from >= end) continue;
            if (e.from > pos) return true;
            pos = Math.max(pos, e.to);
        }
        return pos < end;
    });
    for (const e of edits) {
        if (style === "preview") {
            anchors.set(e.index, e.to);
            continue;
        }
        const own = sentenceAt(e.from);
        if (own < 0 || keepsText[own]) {
            anchors.set(e.index, e.from);
            continue;
        }
        const next = keepsText.findIndex((keeps, i) => keeps && i > own);
        if (next >= 0) {
            anchors.set(e.index, Math.max(e.to, passage.starts[next]));
            continue;
        }
        const previous = keepsText.lastIndexOf(true, own);
        anchors.set(
            e.index,
            previous >= 0
                ? passage.starts[previous] + passage.lengths[previous]
                : e.from,
        );
    }
    return anchors;
}

/** Build an edit for a selection given as passage points; `null` when the
 *  points don't belong to the passage. */
export function makeEdit(
    sentences: PassageSentence[],
    layer: QuotationLayer,
    from: EditPoint,
    to: EditPoint,
    text: string,
): QuotationEdit | null {
    const passage = buildPassage(sentences);
    const f = globalOffset(passage, from);
    const t = globalOffset(passage, to);
    if (f === null || t === null || t < f) return null;
    if (f === t) {
        return {
            layer,
            from,
            to,
            exact: "",
            text,
            context: passage.text.slice(
                Math.max(0, f - INSERTION_CONTEXT_LENGTH),
                f,
            ),
        };
    }
    return { layer, from, to, exact: passage.text.slice(f, t), text };
}
