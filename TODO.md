## 🐞 BUGS
- saving a range quotation wrongly shows "edit" icon
- Bible layout comparison broken

## 🌿 FEATURES
- posthog
- insignias/badges
- caching layer on backend API
- rate-limiting on backend API
- line breaks inside footnotes: a note can't start a new line today, so kant5's in-note 1794 "(†)" additions run
  inline. Needs a markup token in the curated MD + `text_struct` + `md_prose_to_struct` + `struct_to_db` + a
  migration if stored per-sentence + API + the reader's footnote popover

## 🪡 PATCH
- need filter on tags for quotation in editor
- Verify the production build path end-to-end. pnpm --filter @apps/web build && pnpm --filter @apps/web start should
  produce a Node SSR server. We've never actually run it through the proxy. Worth a smoke test before assuming k3s will
  Just Work — particularly because the start script references ./dist/server/server.js and ../client, and I haven't
  verified those paths match what the current TanStack Start build actually emits.
- Remove `books.nodes_per_page` (no longer read since the byte-budgeted page window, migration 0032) once 0032 is
  live on prod: drop migration, the `nodes_per_page` field in `text_struct` model + the three `md_*_to_struct`
  corpus configs + `struct_to_db` import, and regenerate `docs/db/schema.simplified.sql`
- `assets/plato2/LICENSE-NOTE.md` and the about text in `packages/common/src/plato2.rs` list "the
  footnotes identifying the poets Plato quotes" among what is ours, but *Gorgias* has no footnotes: drop the claim, or
  add the footnotes
- *Republic* (plato1) file 116, "The Choice of Lives, and the River of Forgetfulness", opens in the middle of one of
  Burnet's paragraphs (616e). Move its start to the next paragraph, 617d ("This is the word of Lachesis"), in both
  layers, so the spindle passage stays whole in file 115. Test on a scratch database first that quotations anchored in
  the moved sentences survive

## 🏗️ INFRA / EXTERNAL SETUP
- Auth callback       <domain>/api/auth/github/callback
- Stripe webhook      <domain>/api/webhooks/stripe
- Stripe production products and checkout waiver 
- Posthog
- DMARC: tighten _dmarc.scholia.study from p=none → p=quarantine (~mid-Aug 2026,
  once aggregate reports at contact@ show only Resend/SES sending), later → p=reject

## 🤔 MAYBE
- add "commentary, paraphrase, allusion submission to editors for review and approval" 
- how-to-cite-this article, ready with .bib formatting and options

## ✨ NICE-TO-HAVES / FUTURE
- closing the reader entirely should go back to where the user was previous instead of the root page

## 📚 DOCS
- update READMEs

## 🧪 TO TEST
- paid to free tier, check over-quota items are no longer editable
- test input caps
- test editing of sources and persons
- limit quotations for free tier, add a hard limit for paid tier
- limit notes for free tier, add a hard limit for paid tier
- referencing user-generated content does not add a bibliographical detail
- test feedback system
- test public user profile page?
- test special tags (e.g. paying users) to display on a public profile
- stripe payment integration (partially locally tested)