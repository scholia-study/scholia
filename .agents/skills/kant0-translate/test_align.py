"""Tests for the A/B aligner. Run: python3 -m unittest -v test_align (from this directory)."""

import random
import re
import unittest
from collections import Counter, defaultdict
from pathlib import Path

import align
from align import run_alignment, strict_word, loose_word, punctuation, classify_pair, classify_phrase, orth_canon
from corpus import Sent, read_dir
from sentsplit import md_to_rich, split_rich, split_spans

KANT1_MODERNIZED = align.KANT1 / "md_modernized"


def mk(text, idx=0, block="0", kind="body", starts=True, ends=True, style=None, file="f"):
    return Sent(file, block, idx, kind, text, style or [0] * len(text), "1", "", starts, ends)


def texts(md, lang="de"):
    sents, _, _ = split_rich(md_to_rich(md), lang)
    return [s.text for s in sents]


def run(a_texts, b_texts, pairs=None, phrases=None, either=None, spacing=frozenset(), printed=None):
    a = [mk(t, i, block=str(i), file="a") for i, t in enumerate(a_texts)]
    b = [mk(t, i, block=str(i), file="b") for i, t in enumerate(b_texts)]
    wit = None
    if printed is not None:
        p = [mk(t, i, block=str(i), file="b") for i, t in enumerate(printed)]
        vocab = {w for s in b for w in align.Item(s).words}
        wit = align.Witness({s.key: align.Item(s) for s in p}, vocab)
    return run_alignment(a, b, pairs or {}, phrases=phrases, either=either, spacing=spacing, wit=wit)


FILLER = [f"Sentence number {n} talks about entirely different matters like {w} and {v}."
          for n, (w, v) in enumerate([("Raum", "Zeit"), ("Urtheil", "Begriff"), ("Schema", "Kraft"),
                                      ("Ding", "Wesen"), ("Grund", "Folge"), ("Natur", "Freiheit")])]


class Normalisation(unittest.TestCase):
    def test_long_s_and_combining_e(self):
        self.assertEqual(strict_word("ſeyn"), "seyn")
        self.assertEqual(strict_word("Ko\u0364nigin"), "Königin")
        self.assertEqual(strict_word("daß"), "daß")

    def test_case_is_kept(self):
        self.assertNotEqual(strict_word("Sinne"), strict_word("sinne"))

    def test_loose_evens_out_orthography(self):
        self.assertEqual(loose_word("Critik"), loose_word("Kritik"))
        self.assertEqual(loose_word("Erkentniß"), loose_word("Erkenntniß"))
        self.assertNotEqual(loose_word("denn"), loose_word("dem"))

    def test_punctuation_ignores_commas_and_quote_style(self):
        self.assertEqual(punctuation("a, b, c."), punctuation("a b c."))
        self.assertEqual(punctuation("„x“"), punctuation("»x«"))
        self.assertNotEqual(punctuation("a; b."), punctuation("a, b."))


class Splitting(unittest.TestCase):
    def test_abbreviations_do_not_split(self):
        self.assertEqual(len(texts("Das ist z. B. so. Und d. i. jenes. Dann Ende.")), 3)

    def test_forced_split_marker(self):
        self.assertEqual(len(texts("Erster Teil||| Zweiter Teil.")), 2)

    def test_escaped_period_suppresses_split(self):
        self.assertEqual(len(texts("Stoff u.s.f\\. Stoff darzustellen.")), 1)

    def test_stale_escape_is_an_error(self):
        with self.assertRaises(ValueError):
            texts("Nur ein Satz\\. hier.")

    def test_run_break_forces_split(self):
        md = "Satz eins. \u241eerst a) dann b) endlich."
        self.assertEqual(len(texts(md)), 2)

    def test_markers_and_pages(self):
        md = "Vor dem Umbruch. {{{ 12 }}} Nach dem Umbruch. {{ 7 }} Noch ein Satz."
        sents, aa, b = split_rich(md_to_rich(md), "de")
        self.assertEqual([s.page_aa for s in sents], ["", "12", "12"])
        self.assertEqual(b, "7")
        self.assertEqual(sents[1].text, "Nach dem Umbruch.")

    def test_styles(self):
        sents, _, _ = split_rich(md_to_rich("Ein ***Wort*** und **fett** und _a priori_."), "de")
        toks = align.tokenize(sents[0])
        self.assertEqual([(w, s) for w, s in toks if s], [("Wort", 1), ("fett", 2), ("a", 4), ("priori", 4)])

    def test_english_splitter(self):
        self.assertEqual(len(texts("It is e.g. so. Then it ends.", "en")), 2)

    @unittest.skipUnless(KANT1_MODERNIZED.exists(), "kant1 not present")
    def test_matches_pipeline_counts_on_kant1(self):
        sents, _ = read_dir(KANT1_MODERNIZED, "de")
        self.assertEqual(len([s for s in sents if not s.block.startswith("f")]), 4652)


class Classes(unittest.TestCase):
    S = "Der Raum ist keine empirische Vorstellung, die von äußeren Erfahrungen abgezogen worden."

    def test_identical_is_same(self):
        rows = run([self.S] + FILLER, [self.S] + FILLER)
        self.assertEqual({r["class"] for r in rows}, {"same"})

    def test_unapproved_spelling_is_near(self):
        rows = run([self.S.replace("empirische", "empirisch")] + FILLER, [self.S] + FILLER)
        self.assertEqual(rows[0]["class"], "near")
        self.assertIn("empirisch→empirische", rows[0]["diffs"])

    def test_approved_pair_is_same_whichever_side_holds_the_old_form(self):
        a = self.S.replace("Erfahrungen", "Erfarungen")
        rows = run([a] + FILLER, [self.S] + FILLER, {"erfarungen": "erfahrungen"})
        self.assertEqual(rows[0]["class"], "same")
        rows = run([self.S] + FILLER, [a] + FILLER, {"erfarungen": "erfahrungen"})
        self.assertEqual(rows[0]["class"], "same")
        rows = run([a] + FILLER, [self.S] + FILLER, {"erfarungen": "erfahrungen"})
        self.assertEqual(rows[0]["diffs"], "")

    def test_case_difference_is_same_with_case_flag(self):
        rows = run([self.S.replace("Raum", "raum")] + FILLER, [self.S] + FILLER)
        self.assertEqual(rows[0]["class"], "same")
        self.assertIn("case", rows[0]["flags"])
        rows = run([self.S] + FILLER, [self.S] + FILLER)
        self.assertNotIn("case", rows[0]["flags"])

    def test_multiword_spelling_is_same(self):
        a = "Das Urtheil gilt so wol vom Raume als von der Zeit, die beide a priori gegeben sind."
        b = "Das Urtheil gilt sowohl vom Raume als von der Zeit, die beide a priori gegeben sind."
        self.assertEqual(run([a] + FILLER, [b] + FILLER)[0]["class"], "near")
        rows = run([a] + FILLER, [b] + FILLER, phrases={("so", "wol"): ("sowohl",)})
        self.assertEqual(rows[0]["class"], "same")
        self.assertEqual(rows[0]["diffs"], "")

    def test_either_form_is_decided_by_b(self):
        a = "Es kommt hiebey auf folgende Stücke an, die wir hier zu prüfen haben, sagte er."
        either = {"hiebey": {"hiebei", "hierbei"}}
        for modern in ("hiebei", "hierbei"):
            b = a.replace("hiebey", modern)
            self.assertEqual(run([a] + FILLER, [b] + FILLER, either=either)[0]["class"], "same", modern)
        b = a.replace("hiebey", "hierauf")
        self.assertEqual(run([a] + FILLER, [b] + FILLER, either=either)[0]["class"], "near")

    def test_spacing_alone_is_not_a_difference_on_the_list(self):
        apart = "Das gilt so fern als die Erfahrung reicht, und nicht weiter als der Verstand sie führt."
        joined = apart.replace("so fern", "sofern")
        spacing = frozenset({"sofern"})
        for a, b in ((apart, joined), (joined, apart), (apart, apart)):
            self.assertEqual(run([a] + FILLER, [b] + FILLER, spacing=spacing)[0]["class"], "same")
        self.assertEqual(run([apart] + FILLER, [joined] + FILLER)[0]["class"], "near")

    def test_spacing_that_can_change_the_meaning_is_not_accepted(self):
        apart = "Das gilt so bald als die Erfahrung reicht, und nicht weiter als der Verstand sie führt."
        joined = apart.replace("so bald", "sobald")
        spacing = frozenset({"sofern"})
        self.assertEqual(run([apart] + FILLER, [joined] + FILLER, spacing=spacing)[0]["class"], "near")
        self.assertEqual(run([apart] + FILLER, [apart] + FILLER, spacing=spacing)[0]["class"], "same")
        self.assertEqual(classify_phrase("so bald", "sobald", 5, "", {"so": 50, "bald": 50}, {})[0], "rejected")
        self.assertEqual(classify_phrase("so wol", "sowohl", 5, "", {"so": 50, "wol": 50}, {})[0], "rejected")

    def test_one_word_changes_are_never_same(self):
        s = "Das Urtheil ist nicht aus der Erfahrung abgeleitet, sondern dem Gegenstande gegeben."
        for changed in (s.replace("nicht ", ""), s.replace("dem Gegenstande", "den Gegenstande"),
                        s.replace("sondern", "aber"), s + " Zusatz", s.replace("ist", "sei"),
                        s.replace("Urtheil", "Urtheile"), s.replace("Erfahrung", "Erfahrungen")):
            rows = run([changed] + FILLER, [s] + FILLER)
            self.assertNotEqual(rows[0]["class"], "same", changed)

    def test_unrelated_sentence_is_new(self):
        rows = run(["Völlig anderer Gegenstand ohne jede Entsprechung hier im Buche zu finden."] + FILLER,
                   FILLER)
        self.assertEqual(rows[0]["class"], "new")

    def test_split_in_b_is_near(self):
        a = "Der Raum ist keine empirische Vorstellung, und die Zeit ist es auch nicht, weil beide a priori gegeben sind."
        b = ["Der Raum ist keine empirische Vorstellung.", "Auch die Zeit ist es nicht, weil beide a priori gegeben sind."]
        rows = run([a] + FILLER, b + FILLER[:0] + FILLER)
        self.assertEqual(rows[0]["class"], "near")
        self.assertEqual(rows[0]["shape"], "1:2")

    def test_merge_in_b_is_near(self):
        b = "Der Raum ist keine empirische Vorstellung, und die Zeit ist es auch nicht, weil beide a priori gegeben sind."
        a = ["Der Raum ist keine empirische Vorstellung.", "Auch die Zeit ist es nicht, weil beide a priori gegeben sind."]
        rows = run(a + FILLER, [b] + FILLER)
        self.assertEqual([r["class"] for r in rows[:2]], ["near", "near"])
        self.assertEqual(rows[0]["shape"], "2:1")
        self.assertEqual(rows[0]["b_sent"], rows[1]["b_sent"])

    def test_moved_passage_is_found_and_flagged(self):
        moved = "Dieses Stück steht im zweiten Druck an einer ganz anderen Stelle des Werkes, nämlich weit hinten."
        a = FILLER[:3] + [moved] + FILLER[3:]
        b = FILLER + [moved]
        rows = run(a, b)
        row = next(r for r in rows if r["a_sent"] == 3 or r["a_block"] == "3")
        self.assertEqual(row["class"], "same")
        self.assertIn("moved", row["flags"])


class Flags(unittest.TestCase):
    def test_emphasis_flag(self):
        s = "Das Dasein ist kein reales Prädicat von Dingen."
        a = mk(s, 0, "0", style=[0] * 4 + [1] * 6 + [0] * (len(s) - 10), file="a")
        b = mk(s, 0, "0", file="b")
        filler_a = [mk(t, i + 1, str(i + 1), file="a") for i, t in enumerate(FILLER)]
        filler_b = [mk(t, i + 1, str(i + 1), file="b") for i, t in enumerate(FILLER)]
        rows = run_alignment([a] + filler_a, [b] + filler_b, {})
        self.assertEqual(rows[0]["class"], "same")
        self.assertIn("emphasis", rows[0]["flags"])

    def test_paragraph_flag(self):
        s = "Die Erfahrung lehrt uns nicht, daß etwas nicht anders sein könne."
        a = [mk(s, 0, "0", starts=True, file="a")] + [mk(t, 1, str(i + 1), file="a") for i, t in enumerate(FILLER)]
        b = [mk(s, 0, "0", starts=False, file="b")] + [mk(t, 1, str(i + 1), file="b") for i, t in enumerate(FILLER)]
        rows = run_alignment(a, b, {})
        self.assertIn("paragraph", rows[0]["flags"])

    def test_punctuation_flag(self):
        a = "Der Raum ist nicht empirisch; er ist die Form der Anschauung."
        b = "Der Raum ist nicht empirisch: er ist die Form der Anschauung."
        rows = run([a] + FILLER, [b] + FILLER)
        self.assertIn("punctuation", rows[0]["flags"])
        rows = run([a] + FILLER, [a.replace("empirisch;", "empirisch,")] + FILLER)
        self.assertIn("punctuation", rows[0]["flags"])
        rows = run(["Der Raum ist, nicht empirisch."] + FILLER, ["Der Raum ist nicht empirisch."] + FILLER)
        self.assertNotIn("punctuation", rows[0]["flags"])


class PairClassification(unittest.TestCase):
    REJECTED = [("dem", "den"), ("ihm", "ihn"), ("denn", "dann"), ("vor", "für"), ("wenn", "wann"),
                ("sei", "ist"), ("könnte", "konnte"), ("daß", "das"), ("der", "die"),
                ("wieder", "wider")]
    APPROVED = [("kan", "kann"), ("blos", "bloß"), ("nemlich", "nämlich"), ("wol", "wohl"),
                ("erkentniß", "erkenntnis"), ("iezt", "jetzt"), ("cörper", "körper"),
                ("gränze", "grenze"), ("obiect", "objekt"), ("caussalität", "kausalität"),
                ("fodern", "fordern"), ("alsdenn", "alsdann"), ("zweener", "zweier"),
                ("gehöret", "gehört"), ("siehet", "sieht"), ("gehörete", "gehörte"),
                ("führet", "führt"), ("critik", "kritik"), ("zwey", "zwei"), ("sey", "sei"),
                ("theil", "teil"), ("ausser", "außer"), ("existirt", "existiert")]

    def test_grammatical_pairs_never_approved(self):
        for a, b in self.REJECTED:
            self.assertEqual(classify_pair(a, b, 50, {}, {})[0], "rejected", (a, b))

    def test_rulings_for_systematic_respelling_are_approved(self):
        for a, b in self.APPROVED:
            self.assertEqual(classify_pair(a, b, 5, {}, {})[0], "approved", (a, b))

    def test_ordinary_word_of_kant1_is_never_a_spelling(self):
        self.assertEqual(classify_pair("sinne", "sinn", 5, {}, {"sinne": 40})[0], "rejected")
        self.assertEqual(classify_pair("ideen", "jdeen", 3, {}, {"ideen": 90}, suspects={"jdeen"})[0], "rejected")

    def test_inflection_is_rejected(self):
        for a, b in (("gebiete", "gebiet"), ("nutze", "nutzen"), ("vernünftige", "vernünftigen")):
            self.assertEqual(classify_pair(a, b, 5, {}, {})[0], "rejected", (a, b))

    def test_short_words_need_a_ruling(self):
        self.assertEqual(classify_pair("ihm", "im", 5, {}, {})[0], "rejected")

    def test_ambiguous_a_form_is_doubtful_both_ways(self):
        alts = [("könnte", 60), ("konnte", 40)]
        self.assertEqual(classify_pair("könte", "könnte", 60, {}, {}, alts)[0], "doubtful")
        self.assertEqual(classify_pair("könte", "konnte", 40, {}, {}, alts)[0], "doubtful")

    def test_minority_mapping_of_a_clear_a_form_is_rejected(self):
        alts = [("objekt", 75), ("objekte", 5)]
        self.assertEqual(classify_pair("obiect", "objekt", 75, {}, {}, alts)[0], "approved")
        self.assertEqual(classify_pair("obiect", "objekte", 5, {}, {}, alts)[0], "rejected")

    def test_ss_and_sz_never_join_two_words_of_kant1(self):
        vocab_b = {"masse": 5, "maße": 4}
        self.assertEqual(classify_pair("masse", "maße", 3, {}, vocab_b)[0], "rejected")
        self.assertEqual(classify_pair("maße", "masse", 3, {}, vocab_b)[0], "rejected")
        self.assertEqual(classify_pair("bloſſe".replace("ſ", "s"), "bloße", 9, {}, {"bloße": 20})[0], "approved")
        self.assertEqual(classify_pair("daß", "dass", 9, {}, {"dass": 300})[0], "approved")

    def test_normalisation_keeps_umlaut_and_number_apart(self):
        self.assertNotEqual(orth_canon("Vater"), orth_canon("Väter"))
        self.assertNotEqual(orth_canon("Grund"), orth_canon("Gründe"))
        self.assertNotEqual(orth_canon("dem"), orth_canon("den"))

    def shipped(self, name):
        rows = [l.split("\t") for l in (align.HERE / name).read_text(encoding="utf-8").splitlines()
                if l and not l.startswith("#") and not l.startswith("a_form")]
        return rows

    def test_no_a_form_has_two_approved_modern_forms(self):
        for name in ("spelling_pairs.tsv", "spelling_pairs_multiword.tsv"):
            seen = {}
            for row in self.shipped(name):
                self.assertNotIn(row[0], seen, f"{name}: {row[0]} -> {seen.get(row[0])} and {row[1]}")
                seen[row[0]] = row[1]

    def test_shipped_tables_hold_no_grammatical_pair_as_approved(self):
        approved = align.load_pairs(align.HERE / "spelling_pairs.tsv")
        for a, b in self.REJECTED:
            self.assertNotEqual(approved.get(a), b, (a, b))

    def test_hand_rulings_are_kept_by_the_tables(self):
        homes = {"approve": ("spelling_pairs.tsv", "spelling_pairs_multiword.tsv"),
                 "reject": ("spelling_pairs_rejected.tsv",), "either": ("spelling_pairs_either.tsv",)}
        tables = {n: {(r[0], r[1]) for r in self.shipped(n)} for h in homes.values() for n in h}
        for row in self.shipped("spelling_rulings.tsv"):
            if row[0] == "a_form":
                continue
            if any((row[0], row[1]) in t for t in tables.values()):
                self.assertTrue(any((row[0], row[1]) in tables[n] for n in homes[row[2]]), row)

    def test_either_forms_are_not_also_approved(self):
        either = {r[0] for r in self.shipped("spelling_pairs_either.tsv") if r[0] != "a_form"}
        approved = align.load_pairs(align.HERE / "spelling_pairs.tsv")
        self.assertEqual(either & set(approved), set())

    def test_shipped_tables_do_not_overlap(self):
        keys = {}
        for name in ("spelling_pairs.tsv", "spelling_pairs_rejected.tsv", "spelling_pairs_doubtful.tsv",
                     "spelling_pairs_either.tsv"):
            for row in self.shipped(name):
                self.assertNotIn((row[0], row[1]), keys, f"{name} repeats a pair of {keys.get((row[0], row[1]))}")
                keys[(row[0], row[1])] = name


CONTEXT = "Der Begriff der Erfahrung setzt voraus daß wir {} haben und dabei bleiben."


def witnessed(a_word, printed_word, modern_word, extra_modern=()):
    rows = run([CONTEXT.format(a_word)], [CONTEXT.format(modern_word)],
               printed=[CONTEXT.format(printed_word)])
    return rows[0]


class Witness(unittest.TestCase):
    def test_same_printed_word_counts_as_equal(self):
        r = witnessed("Obiect", "Obiect", "Objekt")
        self.assertEqual(r["class"], "same")
        self.assertIn("witness", r["flags"].split(","))
        self.assertEqual(r["witness_words"], "Obiect > Obiect > Objekt")

    def test_folding_allowed_spellings(self):
        for a, printed in (("ſeyn", "sein"), ("Thun", "Tun"), ("gesezt", "gesetzt"), ("Cirkel", "Zirkel".replace("Z", "K")),
                           ("Gegenſtand", "gegenstand"), ("Bäume", "Baeume"), ("Jdee", "Idee")):
            with self.subTest(a=a):
                self.assertEqual(witnessed(a, printed, "Zzyxwort")["class"], "same")

    def test_other_differences_are_never_folded(self):
        for a, printed in (("daß", "das"), ("denn", "dann"), ("Begriffe", "Begriffen"), ("Satz", "Saz"[:2] + "tz"[1:] + "x"),
                           ("Ballen", "Balen"), ("wirkte", "wirkten")):
            with self.subTest(a=a):
                self.assertEqual(witnessed(a, printed, "Zzyxwort")["class"], "near")

    def test_ocr_misreading_allowed_only_if_corrected_form_is_a_word(self):
        rows = run([CONTEXT.format("gesetzt")], [CONTEXT.format("gesetzt")], printed=[CONTEXT.format("geseßt")])
        self.assertEqual(rows[0]["class"], "same")
        rows = run([CONTEXT.format("eriſtirt")], [CONTEXT.format("existiert")],
                   printed=[CONTEXT.format("exiſtirt")])
        self.assertEqual(rows[0]["class"], "near")
        mod = CONTEXT.format("Zzyxwort") + " Das Ding heißt Reiz."
        rows = run([CONTEXT.format("Zzyxwort") + " Das Ding heißt Reitz."], [mod],
                   printed=[CONTEXT.format("Zzyxwort") + " Das Ding heißt Reitz."])
        self.assertEqual(rows[0]["class"], "same")

    def test_spacing_exception_follows_the_witness(self):
        a = "Wir sehen so wohl die Dinge."
        self.assertEqual(run([a], ["Wir sehen sowohl die Dinge."], printed=["Wir sehen so wohl die Dinge."])[0]["class"], "same")
        self.assertEqual(run([a], ["Wir sehen sowohl die Dinge."], printed=["Wir sehen sowohl die Dinge."])[0]["class"], "near")

    def test_printed_text_cannot_excuse_a_changed_word(self):
        r = witnessed("Zwischenwort", "Objekt", "Objekt")
        self.assertEqual(r["class"], "near")

    def test_usage_vor_and_denn_only_in_that_direction(self):
        r = run(["Wir stehen vor dem Haus."], ["Wir stehen für dem Haus."], printed=["Wir stehen für dem Haus."])[0]
        self.assertEqual((r["class"], r["flags"]), ("same", "usage"))
        r = run(["Es ist so denn es muss sein."], ["Es ist so dann es muss sein."], printed=["Es ist so dann es muss sein."])[0]
        self.assertEqual((r["class"], r["flags"]), ("same", "usage"))
        r = run(["Wir stehen für dem Haus."], ["Wir stehen vor dem Haus."], printed=["Wir stehen vor dem Haus."])[0]
        self.assertEqual(r["class"], "near")
        r = run(["Es ist so dann es muss sein."], ["Es ist so denn es muss sein."], printed=["Es ist so denn es muss sein."])[0]
        self.assertEqual(r["class"], "near")

    def test_kant1_typo_is_same_with_flag(self):
        typos = {"bemerkke": ("bemerke", "*")}
        a = [mk("Ich bemerke nur dass es so ist.", file="a")]
        b = [mk("Ich bemerkke nur dass es so ist.", file="b")]
        row = run_alignment(a, b, {}, typos=typos)[0]
        self.assertEqual(row["class"], "same")
        self.assertIn("kant1_typo", row["flags"].split(","))
        self.assertEqual(run_alignment(a, b, {})[0]["class"], "near")
        other = [mk("Ich bemerke nur dass es anders ist.", file="a")]
        self.assertEqual(run_alignment(other, b, {}, typos=typos)[0]["class"], "near")

    def test_heading_flag_on_near_headings(self):
        a = [mk("Des dritten Hauptstücks Von der Ordnung der Dinge", kind="heading")]
        b = [mk("Von der Ordnung der Dinge", kind="heading")]
        rows = run_alignment(a, b, {})
        self.assertEqual(rows[0]["class"], "near")
        self.assertIn("heading", rows[0]["flags"].split(","))

    def test_words_split_by_editorial_brackets_are_joined(self):
        self.assertEqual([t for t, _ in align.tokenize(mk("Er wir[d] ſyntheti[ſch]en"))],
                         ["Er", "wird", "synthetischen"])


@unittest.skipUnless(KANT1_MODERNIZED.exists(), "kant1 not present")
class AgainstKant1(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.sents, _ = read_dir(KANT1_MODERNIZED, "de")

    def test_self_alignment_is_all_same_at_own_position(self):
        rows = run_alignment(self.sents, self.sents, {})
        self.assertEqual({r["class"] for r in rows}, {"same"})
        self.assertTrue(all((r["a_file"], r["a_block"], str(r["a_sent"])) ==
                            (r["b_file"], r["b_block"], str(r["b_sent"])) for r in rows))
        self.assertEqual(len(rows), len(self.sents))

    def test_self_alignment_with_shipped_tables(self):
        pairs = align.load_pairs(align.HERE / "spelling_pairs.tsv")
        phrases = align.load_phrases(align.HERE / "spelling_pairs_multiword.tsv")
        either = align.load_either(align.HERE / "spelling_pairs_either.tsv")
        spacing = align.load_spacing(align.HERE / "spelling_spacing.tsv")
        rows = run_alignment(self.sents, self.sents, pairs, phrases=phrases, either=either, spacing=spacing)
        changed = [r for r in rows if r["class"] != "same"]
        print(f"\nself-alignment with the shipped tables: {len(changed)} of {len(rows)} sentences not same")
        self.assertEqual(len(changed), 0)

    MUTATIONS = {
        "drop nicht": (r"\bnicht\b ?", ""),
        "dem>den": (r"\bdem\b", "den"),
        "könnte>konnte": (r"\bkönnte\b", "konnte"),
        "denn>dann": (r"\bdenn\b", "dann"),
        "vor>für": (r"\bvor\b", "für"),
        "singular>plural": (r"\b(\w+ung)\b(?<!ungen)", r"\1en"),
        "plural>singular": (r"\b(\w+ung)en\b", r"\1"),
    }

    def test_witness_never_lets_a_real_difference_through(self):
        rng = random.Random(11)
        printed, _ = read_dir(align.KANT1 / "md_reviewed", "de")
        wit = align.make_witness(self.sents, align.KANT1 / "md_reviewed")
        body = [s for s in self.sents if s.kind == "body" and s.key in wit.printed
                and wit.printed[s.key].count == align.Item(s).count and len(s.text.split()) > 5]
        picked = rng.sample(body, 300)
        a_sents, b_sents = [], []
        for s in picked:
            at = rng.choice([m.span() for m in re.finditer(r"\w+", s.text)])
            a_text = s.text[:at[0]] + "Zwischenwort" + s.text[at[1]:]
            b_text = s.text[:at[0]] + "Anderwort" + s.text[at[1]:]
            a_sents.append(mk_like(s, a_text))
            b_sents.append(mk_like(s, b_text))
        pairs = align.load_pairs(align.HERE / "spelling_pairs.tsv")
        rows = run_alignment(a_sents, b_sents, pairs, wit=wit)
        self.assertEqual([r for r in rows if r["class"] == "same"], [])

    def test_injected_one_word_changes_never_stay_same(self):
        rng = random.Random(7)
        body = [s for s in self.sents if s.kind == "body"]
        mutated, kinds = {}, {}
        for kind, (pattern, repl) in self.MUTATIONS.items():
            hits = [s for s in body if s.key not in mutated and re.search(pattern, s.text)]
            for s in rng.sample(hits, min(100, len(hits))):
                mutated[s.key] = re.sub(pattern, repl, s.text, count=1)
                kinds[s.key] = kind
        letters = [s for s in body if s.key not in mutated and len(s.text.split()) > 3]
        for n, s in enumerate(rng.sample(letters, 300)):
            words = s.text.split(" ")
            at = rng.choice([i for i, w in enumerate(words) if any(c.isalpha() for c in w)])
            if n % 2:
                del words[at]
                kinds[s.key] = "drop word"
            else:
                words[at] = "Zwischenwort"
                kinds[s.key] = "replace word"
            mutated[s.key] = " ".join(words)
        pairs = align.load_pairs(align.HERE / "spelling_pairs.tsv")
        phrases = align.load_phrases(align.HERE / "spelling_pairs_multiword.tsv")
        either = align.load_either(align.HERE / "spelling_pairs_either.tsv")
        spacing = align.load_spacing(align.HERE / "spelling_spacing.tsv")
        a = [mk_like(s, mutated.get(s.key)) for s in self.sents]
        for label, p, ph in (("no pairs", {}, None), ("shipped pairs", pairs, phrases)):
            rows = {(r["a_file"], r["a_block"], r["a_sent"]): r
                    for r in run_alignment(a, self.sents, p, phrases=ph, either=either if ph else None, spacing=spacing if ph else frozenset())}
            by_kind = defaultdict(Counter)
            for k in mutated:
                by_kind[kinds[k]][rows[k]["class"]] += 1
            print(f"\ninjected changes ({label}), {len(mutated)} sentences:")
            for kind, c in by_kind.items():
                print(f"  {kind:16} {dict(c)}")
            survivors = [(kinds[k], k) for k in mutated if rows[k]["class"] == "same"]
            self.assertEqual(survivors, [])
        untouched = [r for key, r in rows.items() if key not in mutated]
        self.assertGreater(sum(r["class"] == "same" for r in untouched), 0.999 * len(untouched))


def mk_like(s, new_text):
    if new_text is None:
        return s
    return Sent(s.file, s.block, s.index, s.kind, new_text, [0] * len(new_text),
                s.page_aa, s.page_b, s.starts_block, s.ends_block)


if __name__ == "__main__":
    unittest.main()
