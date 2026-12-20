"""Tests for the draft assembler. Run: python3 -m unittest -v test_assemble (from this directory)."""

import tempfile
import unittest
from pathlib import Path

import assemble
from assemble import RUN_BREAK, apply_edits, emit, parse_text, propose, slugify, strip_brackets


def roundtrip(md, edits=()):
    p = parse_text(md)
    text, style, events = apply_edits(p.text, p.style, p.events, list(edits))
    return emit(text, style, events)


class ParseEmit(unittest.TestCase):
    def test_identity_keeps_markers_emphasis_and_footnotes(self):
        md = "Erste ***Sperrung*** und _a priori,_ dann {{{ 12 }}} weiter[^*], Ende."
        self.assertEqual(roundtrip(md), md)

    def test_run_lines_survive(self):
        md = "Satz eins.\n+ Lauf zwei, hier."
        self.assertEqual(roundtrip(md), md)

    def test_replacement_keeps_emphasis_on_same_word(self):
        md = "Der ***Raum*** ist."
        p = parse_text(md)
        i = p.text.index("Raum")
        self.assertEqual(roundtrip(md, [(i, i + 4, "Raumes")]), "Der ***Raumes*** ist.")

    def test_marker_inside_replaced_word_moves_to_its_end(self):
        md = "ein ſei{{{ 5 }}}ner Teil"
        p = parse_text(md)
        i = p.text.index("ſeiner")
        self.assertEqual(roundtrip(md, [(i, i + 6, "seiner")]), "ein seiner {{{ 5 }}} Teil")

    def test_marker_moves_after_following_punctuation(self):
        self.assertEqual(roundtrip("andererseits {{{ 5 }}}, begrenzt"), "andererseits, {{{ 5 }}} begrenzt")

    def test_space_before_footnote_ref_dropped(self):
        self.assertEqual(roundtrip("verborgen [^*], dessen"), "verborgen[^*], dessen")

    def test_mixed_style_compound_keeps_emphasis_on_the_tail(self):
        md = "Transſcendental-***Philoſophie*** ist"
        p = parse_text(md)
        i = p.text.index("Transſ")
        j = p.text.index(" ist")
        out = roundtrip(md, [(i, j, "Transzendentalphilosophie")])
        self.assertIn("***", out)
        self.assertTrue(out.rstrip().endswith("ist"))
        self.assertIn("philosophie***", out)

    def test_overlapping_edits_refused(self):
        with self.assertRaises(ValueError):
            apply_edits("abcdef", [0] * 6, [], [(0, 3, "x"), (2, 4, "y")])


class Brackets(unittest.TestCase):
    def test_brackets_removed_letters_kept(self):
        p = parse_text("Das [ge]fallen ſei.")
        text, _, _ = strip_brackets(p.text, p.style, p.events)
        self.assertEqual(text, "Das gefallen ſei.")

    def test_space_before_bracketed_punctuation_dropped(self):
        p = parse_text("liegen [:] ſo")
        text, _, _ = strip_brackets(p.text, p.style, p.events)
        self.assertEqual(text, "liegen: ſo")

    def test_without_brackets_spares_footnote_refs(self):
        self.assertEqual(assemble.without_brackets("a [b] c[^*] d"), "a b c[^*] d")


class Tokens(unittest.TestCase):
    pairs = {"ſeyn": "sein", "Raum": "Raum"}

    def mod(self, words, vocab=()):
        return assemble.modernise_tokens([(w, 0) for w in words], {"seyn": "sein"}, {}, frozenset(), set(vocab))

    def test_table_word_changed_and_not_unknown(self):
        (_, _, text, unknown), = self.mod(["seyn"])
        self.assertEqual((text, unknown), ("sein", False))

    def test_unlisted_word_is_unknown_unless_in_vocab(self):
        self.assertTrue(self.mod(["Darinnen"])[0][3])
        self.assertFalse(self.mod(["Darinnen"], ["darinnen"])[0][3])

    def test_etc_and_digits_and_single_letters(self):
        self.assertEqual(self.mod(["ꝛc"])[0][2:], ("etc", False))
        self.assertFalse(self.mod(["1781"])[0][3])
        self.assertFalse(self.mod(["a"])[0][3])


class Proposals(unittest.TestCase):
    pairs = {"andern": "andern", "ſeyn": "sein"}

    def test_spelling_difference_goes_to_kant1(self):
        self.assertEqual(propose(["Raums"], ["raumes"], {})[0], "kant1")

    def test_e_in_ending_goes_to_kant1(self):
        self.assertEqual(propose(["andern"], ["anderen"], {})[0], "kant1")
        self.assertEqual(propose(["unsres"], ["unseres"], {})[0], "kant1")

    def test_spacing_goes_to_kant1(self):
        self.assertEqual(propose(["so", "bald"], ["sobald"], {})[0], "kant1")
        self.assertEqual(propose(["an", "statt"], ["anstatt"], {})[0], "kant1")

    def test_other_word_goes_to_print(self):
        self.assertEqual(propose(["Gegenstände"], ["Objekte"], {})[0], "print")

    def test_tense_or_mood_goes_to_print(self):
        self.assertEqual(propose(["müsse"], ["müsste"], {})[0], "print")
        self.assertEqual(propose(["suchte"], ["sucht"], {})[0], "print")

    def test_einig_to_einzig_goes_to_kant1(self):
        self.assertEqual(propose(["einigen"], ["einzigen"], {})[0], "kant1")


class Names(unittest.TestCase):
    def test_slugify(self):
        self.assertEqual(slugify("Der Transzendentalen Ästhetik Erster Abschnitt. Von dem Raume."), "der_transzendentalen_aesthetik_erster_abschnitt_von_dem_raume")
        self.assertEqual(slugify("Größe & Maß"), "groesse_mass")


class Check(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = assemble.check_inputs()
        cls.original = next(assemble.KANT0.joinpath("md_reviewed").glob("009_*.md"))
        cls.args = None

    def run_check(self, content):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / self.original.name
            path.write_text(content, encoding="utf-8")
            return assemble.check_file(path, *self.inputs)

    def finished_draft(self):
        import io
        from contextlib import redirect_stdout

        with tempfile.TemporaryDirectory() as d, redirect_stdout(io.StringIO()):
            assemble.cmd_build(type("A", (), {"out": d, "only": "009"})())
            text = next(Path(d).glob("009_*.md")).read_text(encoding="utf-8")
        return "\n".join(l for l in text.split("\n") if not l.startswith("<!--"))

    def test_fresh_draft_with_comment_is_refused(self):
        errors, _ = self.run_check("<!-- near s1 -->\n" + self.finished_draft())
        self.assertTrue(any("comment left" in e for e in errors))

    def test_finished_draft_passes(self):
        errors, review = self.run_check(self.finished_draft())
        self.assertEqual(errors, [])
        self.assertIsInstance(review, list)

    def test_dropped_marker_is_refused(self):
        errors, _ = self.run_check(self.finished_draft().replace("{{{ 23 }}}", "", 1))
        self.assertTrue(any("markers" in e for e in errors))

    def test_dropped_emphasis_is_refused(self):
        errors, _ = self.run_check(self.finished_draft().replace("_a priori,_", "a priori,", 1))
        self.assertTrue(any("emphasis" in e for e in errors))

    def test_long_s_is_refused(self):
        errors, _ = self.run_check(self.finished_draft().replace("Raum", "Raum\u017f", 1))
        self.assertTrue(errors)

    def test_space_before_comma_is_refused(self):
        errors, _ = self.run_check(self.finished_draft().replace("Sinnes,", "Sinnes ,", 1))
        self.assertTrue(any("space before punctuation" in e for e in errors))

    def test_unlisted_word_change_is_listed_not_refused(self):
        errors, review = self.run_check(self.finished_draft().replace("Vorstellung", "Gemache", 1))
        self.assertEqual(errors, [])
        self.assertTrue(any("Gemache" in r for r in review))


if __name__ == "__main__":
    unittest.main()
