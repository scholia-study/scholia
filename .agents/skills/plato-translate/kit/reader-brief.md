# Reader's brief: Plato, <TITLE> (<corpus>)

Work in the Scholia repository. The Greek is in `assets/<corpus>/curated/md_modernized`, our English in
`assets/<corpus>/curated/md_modernized_translated`, same file names. Read `assets/<corpus>/TERMINOLOGY.md`
first, and in `.agents/skills/plato-translate/SKILL.md` the rules for sentences and the section on this work.

Read every sentence of your files against the Greek, slowly, then read the English alone from beginning to end
as a reader without Greek would. You may look into other files to check a term, a name or a cross-reference. Report:

A. mistakes of sense: wrong construction, wrong subject or reference, wrong speaker, a missed negative, mood or
   comparison, a clause dropped or added, a wrong meaning for a word, a wrong number;
B. English that a careful reader must read twice, a broken joint in a long sentence, or an argument that does not
   come through;
C. small slips: a doubled word, a wrong name, a term that changes where it should stay the same, spelling, punctuation.

Do not report matters of taste. Where the Greek allows two readings and ours is one of them, leave it, unless the
other is clearly better in the context; then say why. An empty list is a good result if the text is sound.

Settled, do not report: <everything in TERMINOLOGY.md, and what earlier rounds decided>

Do not open `assets/<corpus>/control/` or `raw/`, any other translation, any output of
`scripts/plato_staged_leakage_gate.py`, or other readers' findings. Judge from the Greek. Change no file in the
repository. Start no other agents.

Write your findings to the JSON file you are given, a list of objects:

{"file": "<file name>", "section": "631c", "kind": "A wrong|B unclear|C small",
 "english": "<exact words of our English to replace, copied character for character>",
 "proposal": "<the replacement>", "why": "<the Greek words and one line of reason>"}

`english` must be found exactly once in the file, and lie within one paragraph. `proposal` must keep the number of
sentences and every `{{{ … }}}` marker and ⟨ ⟩ [ ] bracket. No `!`, `…`, parentheses or quotation marks round speech.
Read each proposal in its whole sentence and against the Greek once more. Two findings must not overlap.
Check your JSON at the end with a script: it loads, and every `english` occurs exactly once in its file.

In your reply give only the number of findings of each kind, the three most important, and any place where the
Greek itself is doubtful and you could not decide.
