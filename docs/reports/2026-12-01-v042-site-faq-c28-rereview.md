PASS

# C28 site FAQ: re-review (round 2 of 2)

Branch `fix/v042-site-faq-c28`, diff `origin/main...HEAD` (commits 93b60c96, 99f52ca5, fba69c5c, 1df40396, 2b6c1d0a). Files: `site/index.html` (1 line), `engine/tests/site.rs` (+18), `docs/reports/2026-12-01-v042-site-faq-c28-review.md` (the round 1 report). No contract-list file is in the diff. The branch does not touch `site/privacy.html`, `site/terms.html`, `site/pilot-privacy.html` or `site/releases/`.

## Round 1 findings

**I1: closed.** `site/index.html:446` now ends: "Unless you choose This computer only, a copy of your tasks and notes is also kept in your Knowlu account, so every computer you sign in on opens on the same day." This matches `site/privacy.html:52` almost word for word ("Your tasks and notes live ... unless you choose This computer only, in your Knowlu account, so every computer you sign in on opens on the same day") and agrees with `site/terms.html:52` and `privacy.html:80`. The fixer added "of your tasks and notes" to the sentence round 1 proposed. I accept that wording: it is privacy.html's own phrase, and it stops a reader from taking "a copy" to mean a copy of the estimates. The pin at `engine/tests/site.rs:73-76` pins the same string. It reads the FAQ section through `id="questions"` (`index.html:440`), and `plain()` collapses whitespace, so it would have failed before 1df40396 and passes after it.

**M1: closed.** The doc comment at `engine/tests/site.rs:62-65` now says the cloud makes the judgments and, unless the student chose This computer only, keeps a copy of the vault (privacy.html).

## Did the fixes bring in anything new?

Nothing.
- Every claim in the new answer has a source. "Ranked into your day on your computer" comes from terms.html:52, "The ranking runs on your computer". The estimates made by the servers come from terms.html:52, on how long something will take, and privacy.html:61, on the excerpt each judgment needs. The copy in the account comes from privacy.html:52 and :80. The passwords staying on the computer come from privacy.html:61, "your coursework logins ... never leave this machine".
- The answer still holds with This computer only. The estimates are still made on the servers (privacy.html:61), and the account sentence is conditioned on that choice.
- The word "AI" does not appear, and `says_ai(faq) == 0` is asserted. No banned word (FERPA, compliant, certified) was added.
- A grep of `app/`, `scripts/`, `engine/tests/` and `site/` (outside `releases/`) found no other pin on "plan your day" or "servers to plan". The only matches are the new test's comment and its negative assertion.
- Both changed files are LF (no CR in the diff). No new data class, no `PRIVACY_VERSION` change, no workflow change.

## Still open

Nothing from review. This round did not compile or run the test. The fixer had no warm build, so CI's workspace run is the gate for `the_faq_says_the_day_is_ranked_on_the_computer`.

## For the controller

- Let CI's workspace test run gate the merge. I see no reason for the new test to fail.
- Do the rendered check of the homepage FAQ yourself (this answer is now three sentences longer than before), as the fixer noted.
