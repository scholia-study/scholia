const LEADING_ARTICLES = new Set([
    "the",
    "a",
    "an",
    "der",
    "die",
    "das",
    "ein",
    "eine",
    "le",
    "la",
    "les",
    "l'",
    "un",
    "une",
    "ὁ",
    "ἡ",
    "τὸ",
    "τό",
]);

/** The seal's letter: the first letter of the first word that isn't a
 * leading article ("The Round Table" → R). */
export function sealInitial(name: string): string {
    const words = name.trim().split(/\s+/);
    while (words.length > 1 && LEADING_ARTICLES.has(words[0].toLowerCase())) {
        words.shift();
    }
    const [first = ""] = Array.from(words[0] ?? "");
    return first.toUpperCase();
}
