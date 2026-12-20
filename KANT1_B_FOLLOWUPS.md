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

## To check

- **Table of contents.** The nesting of "Anhang zur transzendentalen Dialektik".
- 083 heading: `mathematischtranszendentalen` beside `dynamisch-transzendentalen`; should be written alike. The label
  is in `common::kant1::toc` / `toc_mod`, and the file name and node slug are made from it, so the change renames the
  file and moves the URL.

## The English is more contorted than the German

Seen while reusing kant1's sentences for the A edition (A 405–642 read closely). Many sentences are correct in sense but
far from Kant's plain wording, probably because they were reworded to get under the overlap gate. Examples: "would fain
advance to" (A 624), "wrenched entirely away from its proper vocation" (A 636), "on the strength of naked ideas" (A 638),
"is borne in upon the eye with great clarity" (A 450), "Bare operative nature, then, outstrips your every concept"
(A 487). Since 2026-12-19 the rule is: 4 % hard limit, 3 % warning, and never twist Kant's language to escape a match.

## Reported while translating A 405-856

Found by the translation agent; the numbers are kant0's, not kant1's. Checked against kant1 on 2026-12-20: German and
English have the same footnote markers and question marks in every paragraph, and `**` is kant1's second emphasis level,
paired in both layers. Nothing to change in kant1 from this list, except perhaps the sense points below.

- **Sense, unchecked:** 107 6.4 "correctness" for Nichtigkeit; 110 2.2; 115 2.1 "from a time even prior to the peoples'
  rude condition"; 105 7.6; 073 14.9; 076 18.9; 062 3.5 "transcendental" / "transcendent".
