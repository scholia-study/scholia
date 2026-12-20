# B edition (kant1): issues to return to

Found while preparing the A edition (kant0) and while linking commentaries. Nothing here has been changed in kant1.
File names are under `assets/kant1/curated/`.

## Missing text

- **B 305, a whole paragraph (two sentences)** is missing in all three layers of file 051 (phenomena and noumena). It stands
  between "… synthetische Grundsätze _a priori_ geben könne." and "Es liegt indessen hier …", i.e. between sentences 1644
  and 1645. Text from the scan (AA III 208, lines 16-29, `assets/kant1/raw/pages/page-217.png`):

  > Es kann daher rathſam ſein, ſich alſo auszudrücken: die reinen Kategorien ohne formale Bedingungen der Sinnlichkeit
  > haben bloß transſcendentale Bedeutung, ſind aber von keinem transſcendentalen Gebrauch, weil dieſer an ſich ſelbſt
  > unmöglich iſt, indem ihnen alle Bedingungen irgend eines Gebrauchs (in Urtheilen) abgehen, nämlich die formalen
  > Bedingungen der Subſumtion irgend eines angeblichen Gegenſtandes unter dieſe Begriffe. Da ſie alſo (als bloß reine
  > Kategorien) nicht von empiriſchem Gebrauche ſein ſollen und von transſcendentalem nicht ſein können, ſo ſind ſie von gar
  > keinem Gebrauche, wenn man ſie von aller Sinnlichkeit abſondert, d. i. ſie können auf gar keinen angeblichen Gegenſtand
  > angewandt werden; vielmehr ſind ſie bloß die reine Form des Verſtandesgebrauchs in Anſehung der Gegenſtände überhaupt
  > und des Denkens, ohne doch durch ſie allein irgend ein Object denken oder beſtimmen zu können.

  - The A edition has the paragraph (kant0 sentences 1391-1392), so its modernised text and English can be reused.
  - Adding it moves every later sentence number up by two, so the sentence numbers in all link files that point to
    later kant1 sentences (`assets/links/internal/` and `assets/links/external/`) must be moved in the same change.
  - Grier pp. 82, 83 and 85 n. 24 cite this paragraph and are linked to kant0 for now; move them to kant1 afterwards.

## Probable errors

- **A 318 "copy-like".** The print has "copeylichen Betrachtung".
  - `md_modernized/061_1_abschnitt_von_den_ideen_ueberhaupt.md`: "körperlichen Betrachtung" → "kopeilichen Betrachtung"
  - `md_modernized_translated/061_section_1_on_ideas_in_general.md`: "corporeal contemplation" → "copy-like contemplation"
- **B 179 "sehe".** `037_1_hauptstueck_von_dem_schematismus_der_reinen_verstandesbegriffe.md`, both German layers:
  "fünf Punkte hintereinander sehe" is probably an OCR misreading of "setze", which A prints. Check the B scan, then the English.

- **English, general remarks on the Aesthetic** (`md_modernized_translated/`, the section on A 43–44 / B 61–62):
  - "nicht bloß undeutlich, sondern gar nicht" is rendered "not obscurely but not whatsoever"
    → "not merely indistinctly but not at all" (as in the A text).
  - "that appearance (the appearance)": "jene (die Erscheinung)" → "the former (the appearance)".

## To check

- **A 61 "Vorgebens".** The B text has "Vorgehens"; check which B prints.
- **B 144 "Einer Anschauung" (§21, sentence 858).** `md_reviewed/034_2_…` has "eines gegebenen Mannigfaltigen Einer
  Anschauung"; `md_modernized` has a plain "einer", so the stress on *one* intuition is lost. In §20 (sentence 854) the
  same word is kept as emphasis, "***einer***". Allison (*Kant's Transcendental Deduction*, p. 370) relies on both.
- **Table of contents.** The nesting of "Anhang zur transzendentalen Dialektik".
- **071 second antinomy, small grammar points left as printed in B, corrected in A:**
  "vieler einfachen Veränderungen" → "einfacher"; "die einfachen Substanzen als deren Elemente" → "dessen" (of the composite).

- 078 (Zeno section) `decomponierenden` → `dekomponierenden`, spelling only; changed in the A text.
- 083 heading: `mathematischtranszendentalen` beside `dynamisch-transzendentalen`; should be written alike.

## Already corrected in the working tree, not committed

Typing errors in `md_modernized`: `034_2_…` bewusstsein, `071_…` bemerke, `114_…` Grundsätze.

## The English is more contorted than the German

Seen while reusing kant1's sentences for the A edition (A 405–642 read closely). Many sentences are correct in sense but
far from Kant's plain wording, probably because they were reworded to get under the overlap gate. Examples: "would fain
advance to" (A 624), "wrenched entirely away from its proper vocation" (A 636), "on the strength of naked ideas" (A 638),
"is borne in upon the eye with great clarity" (A 450), "Bare operative nature, then, outstrips your every concept"
(A 487). Since 2026-12-19 the rule is: 4 % hard limit, 3 % warning, and never twist Kant's language to escape a match.

## Wrong sense in the English, checked against the German

- **B 224 (044 Analogies, sentence 1223).** "we set the category itself off to the side, as a restricting condition" turns
  Kant round. In "oder jener vielmehr als restringierende Bedingung … zur Seite setzen", `jener` is the dative for the
  category: the *schema* is set beside the category as the category's restricting condition. Found through Allison,
  *Kant's Transcendental Deduction*, p. 119.

## Reported while translating A 405-856, not yet checked

Found by the translation agent in `md_modernized_translated`. B's German may explain some; check before changing. Numbers are
kant1 file or section as the agent gave them (A file numbers), block.sentence.

- **Sense:** 107 6.4 "correctness" for Nichtigkeit; 110 2.2; 115 2.1 "from a time even prior to the peoples' rude condition";
  105 7.6; 073 14.9; 076 18.9; 062 3.5 "transcendental" / "transcendent".
- **One German sentence split into two:** 075 18.3, 076 f0.1, 078 4.3, 080 12.3, 081 6.0, 088 5.0, 095 8.6, 096 4.1.
- **Wrong or misplaced footnote references:** 070 12.0, 13.2; 072 6.1, 11.3, 15.0, 18.6; 077 3.2; 079 1.1; 083 7.3;
  093 2.1, 6.1, 18.0; 095 7.1; 114 20.5 (`[^*]` for `[^**]`).
- **Wrong "?" or "!":** 098 4.4, 099 10.3, 101 7.0, 13.1, 102 5.1, 108 10.7.
- **Emphasis:** bold `**` where the other files use `***`: 062, 081 4.1, 5.0, 087 1.5, 093 f0.1, 105 18.0, 21.0, 22.0, 112 9.0;
  broken spans: 079 4.0, 111 8.5; stray emphasis in many places.
- **German, "zehnte etc. Jahrhundert"** (Architectonic): the parser ends a sentence at "etc."; write `etc\.` in all layers, as in A.
