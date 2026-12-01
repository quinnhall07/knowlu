PASS
Verdict: PASS_WITH_FIXES. I1 must be closed before the push. M1 is a one-line comment fix.

# Review: C28, the site FAQ sentence (branch `fix/v042-site-faq-c28`)

Base: `origin/main`. Diff: `git diff origin/main...HEAD`, 2 commits (`93b60c96` test, `99f52ca5` site), 2 files:
`engine/tests/site.rs` (+13) and `site/index.html` (1 line, line 446). Size: Small.

## What checks out

- **Scope.** Only the FAQ answer at `site/index.html:446` changed. No other line on the page moved. No legal page
  (`privacy.html`, `terms.html`, `pilot-privacy.html`) and nothing under `site/releases/` is in the diff.
- **Contracts and fixtures.** No contract-list file is in the diff, and nothing under `engine/tests/fixtures/`.
  `engine/tests/site.rs` is not an oracle, sync or entitlement test.
- **Line endings.** Both files are `i/lf w/lf`, and the diff carries no CR.
- **Single-user assumptions.** There are none.
- **The word "AI".** The page has none, and the new test checks the FAQ for it.
- **Old pins.** Nothing pinned the old sentence. The only matches for "servers to plan" / "plan your day" outside
  `site/` are the new test's own lines (`engine/tests/site.rs:63,70`).
- **The test fails without its code.** `id="questions"` is at `site/index.html:440` and its `</section>` is at :450,
  so the slice is the FAQ. Against `origin/main`'s line 446, assertion 1 (`!contains("servers to plan your day")`)
  fails, and so does assertion 2 (`contains("is ranked into your day on your computer")`). Assertion 3 (no "AI")
  passes either way; it is a guard and not part of the red. `plain`, `says_ai`, `site` and `fs` are all in the
  file already (`:268`, `:778`, `:14`, `:11`), so it should compile. It has not been run; CI is the gate.
- **Every statement in the new sentences is backed by the legal pages:**
  - "is ranked into your day on your computer" is backed by `site/terms.html:52`: "From those it ranks the work
    you already have and puts the day in front of you. The ranking runs on your computer." Also by `terms.html:120`:
    "the ranking is deterministic and runs on your machine".
  - "Knowlu's servers make the estimates it ranks with, like how long something will take" is backed by
    `terms.html:52`: "The judgments it ranks with — how long something will take, how much it matters — are made
    by a language model in our cloud". Also by `site/privacy.html:61`: "Knowlu still sends our servers ... the
    excerpt each judgment needs, for one call".

## Findings

### I1 (Important): the FAQ no longer says the student's work reaches Knowlu's account

**Where:** `site/index.html:446`

**Rule:** privacy (each data class is disclosed where the site talks about it), and the task's "nothing a student
sees gets worse". The task also says to match what the legal pages say about "what goes to the cloud".

**Problem:** The old sentence was wrong about where planning happens, but it did tell the reader that what Knowlu
reads goes to Knowlu's servers. The new answer says the passwords stay on the computer, that what Knowlu reads is
ranked on the computer, and that the servers make the estimates. A reader will conclude that their assignments
stay on their computer and only estimates come back from the servers. By default that is not true:
- `site/privacy.html:52` (the one-line promise) says the work also lives "unless you choose This computer only,
  in your Knowlu account".
- `privacy.html:80` says the account holds "the text of every task and note, and the journal".
- `terms.html:52` makes the same point in the very paragraph the new copy paraphrases: "What it finds is kept as
  plain files on your computer and, unless you choose This computer only, in your account."

The author named this as a ruling, but the cost is bigger than "a reader could think": the homepage now discloses
less about data leaving the device than the sentence it replaces.

**Failure scenario:** A prospective pilot student reads the FAQ on a phone, decides "my coursework stays on my
laptop", and signs up. Later they read `privacy.html` and find that every task and note is copied to the account
unless they chose This computer only. The homepage made an under-disclosure the privacy policy contradicts. That
is the same kind of gap C28 exists to close, only now in the other direction.

**Fix:** In `site/index.html:446`, append one sentence after "...like how long something will take.", inside the
same `<p class="faq-a">`:

> Unless you choose This computer only, a copy is also kept in your Knowlu account, so every computer you sign in on opens on the same day.

This is backed word for word by `privacy.html:52` ("unless you choose This computer only, in your Knowlu account,
so every computer you sign in on opens on the same day") and by `terms.html:52`. It makes no new claim and does
not use the word "AI".

In the same commit, add one assertion to `the_faq_says_the_day_is_ranked_on_the_computer` (`engine/tests/site.rs`,
after line 71):

```rust
assert!(text.contains("Unless you choose This computer only, a copy is also kept in your Knowlu account"), "the FAQ must say the work is also in the account (C28, privacy.html's promise)");
```

Run the test before the copy change to see it fail, as the TDD rule asks.

### M1 (Minor): the test's comment repeats the omission

**Where:** `engine/tests/site.rs:62-64`

**Rule:** accuracy of a pin's stated reason.

**Problem:** The doc comment says "only the judgments are made in the cloud". That is true of judgment, but read
next to I1 it suggests the cloud holds nothing else. The next person to edit the FAQ will take the pin's comment
as the rule.

**Failure scenario:** A later copy edit removes the account sentence I1 adds, and cites this comment ("only the
judgments ... in the cloud") as the reason.

**Fix:** Replace lines 63-64 from "but the ranking runs" on with: "but the ranking runs on the computer
(terms.html); the cloud makes the judgments it ranks with and, unless the student chose This computer only, keeps
a copy of the vault (privacy.html). The FAQ says so now, and never says "AI" (site brief)."

## Not findings

- **"Estimates" for "judgments".** This is fine in the page's voice. "Like how long something will take" is the
  terms' own example.
- **Leaving out the zyBooks/VHL replies and the email flows.** Fine for a one-line FAQ once I1 is in. The answer
  does not say "only", and the privacy page lists them.
- **No ledger line appended.** The dispatch named no ledger.
- **Not run and not viewed rendered.** CI runs the test. The rendered check is the controller's.
