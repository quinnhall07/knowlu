PASS

# Review: v0.4.3's last two pieces (the rank test for a hand-made class note, and the focus guard on a class's status answer)

2026-12-03. `reviewer` (Opus 5.5, high) read `09e1c67a..HEAD`: T17r `32539f20` (new `engine/tests/course_order.rs`) and T15c `f83d8b6b` (`app/static/js/pages/class.js`, `app/tests/ui_classes.rs`). Verdict: PASS, no findings, so there was nothing to fix and no second round.

## The controller's record

- **Why these two:** T17's review asked for a `rank` test that pins `state/course-order.json` for a class note made by hand; T15's re-check left one focus case open. Both are closed here.
- **The gate at the head**, as the builders ran it: 3560 passed, 0 failed, 3 ignored (the three by design), in two parts because one run met the ten-minute limit; the only warning was the accepted `.rsrc` line. `scripts/ui-fixture/checks/t13.py`: 40 of 40.
- **The engine agrees with `docs/surface/anatomy.md` §3.17 on all four cases** of the hand-made note; no document or engine line had to change.

---

PASS

## Review: feat/v043-rest, 09e1c67a..HEAD (T17r, T15c)

Worktree:  Range: `09e1c67a..HEAD`, two commits, three files:
- `engine/tests/course_order.rs` (new, +330)
- `app/static/js/pages/class.js` (+3/-2)
- `app/tests/ui_classes.rs` (+5)

I did not build or run anything. Every check below comes from reading the code.

### Scope and gates
- **Contract list, fixtures, references:** no contract-list file and nothing under `engine/tests/fixtures/`. No frozen or surface reference changed. `course_order.rs` is not one of the oracle, sync or entitlement tests.
- **Line endings:** the diff has no CR bytes, so all three files are LF.
- **Single-user assumptions:** none. The scratch vaults hold made-up slugs (`abc-050`, `pqr-110` and so on) and made-up ids. They live under `std::env::temp_dir()` and are keyed by process id, as in sibling tests such as `cli_human_actor.rs` and `evening_rank.rs`.
- **Commit messages:** each says what the commit pins or changes and why, and each ends with the attribution line.

### T17r: `rank` and a hand-made class note (32539f20)
The test checks what anatomy §3.17 says, sentence by sentence, against `surface::course_order` (`engine/src/surface.rs:2524`) and `write_course_order` (`:2563`).
- **Case 1, an id-less note.** After one `rank`, the note carries an opaque id (`ids::is_id`). The journal holds exactly one `op: create` for it (`via: external`, actor `student`), and its `ts` equals the file's modified time after the id pass. The order file dates the note by that record's vault-local date, and the slots follow (date, slug). A second `rank` adds no create and leaves the order file byte-identical.
  - A build whose `detect_external` stopped journaling would fail at `creates.len() == 1`.
  - A build that left the note undated would fail at the map equality.
- **Case 2, a copied note with its own valid id and an older modified time.**
  - The id is kept, and the create's `ts` is exactly `2025-08-20T03:30:00.000Z`.
  - The date is `2025-08-19`, the Chicago date, not the UTC one, so a build that read the date in UTC or in the machine's zone would fail.
  - The note sorts ahead of the wizard's classes.
  - A build that re-id'd a valid id, or stamped the run's own time instead of the file's, would fail.
- **Case 3, the file's bytes.** The file is exactly `dumps_value(&{...}) + "\n"`. That matches `write_course_order` and anatomy's "through `ledger::dumps_value`". A second rank keeps the bytes.
- **Case 4, where `detect_external` does not run.** Both stop conditions are covered: no `system:migration` create, and a bad `config/actor.yaml` (`human_actor: alice`). In both, the notes get ids but no create record, the order file leaves them out, and they sort after the dated classes by slug. The older modified time is put on the later slug, so a build that sorted undated notes by modified time would fail.
- **Clock and zone.** File times are set by the test. `rank` and `surface` get a fixed `--today` and `--now`. The vault names its own zone, which `cli::vault_zone` reads ahead of the machine's.
  - The one value read from the wall clock is the modified time the id pass leaves on an id-less note. Case 1 reads that time back from the file and checks the record and the order file against it.
  - The fixed order at line 226 assumes only that the run is later than 2025-08-25, which is always true on a real machine.
- **Machine.** `rank` and `surface` run on scratch vaults that have no `credential_target` and no feed URL. The test opens no network connection and calls no real Credential Manager. Each scratch vault is removed at the end of its test (left behind only if an assertion fails, as in the sibling tests).
- **Scope.** This commit adds a test of existing behaviour only and changes no engine code. It closes the test owed by the T17 docs review (I1) and by the dated line under D8 in the shown-design spec. The builder reports that each case went red when its expectation was broken on purpose.

### T15c: focus after End or Make current (f83d8b6b)
- **The change.** The changed line is `class.js:345`, `if (next && next.getAttribute("data-course-id") === id) { next.focus(); }`. The `var held` and `var next` lines are unchanged, so both conditions still hold: nothing holds focus, and the control belongs to the class that was written.
- **Why the comparison holds.**
  - The attribute is written as `h(k.id)` (`:319`), and `getAttribute` returns the unescaped value.
  - The `id` passed in is that same attribute, read off the pressed button (`:412`, `:414`).
  - So the same class's page always matches. Another class's page never does.
- **Undo** calls `writeStatus(id, undo)` with no `say`. `next` is then null, so Undo still moves no focus, as before.
- **Nothing else in class.js moved.** The only other change is one added comment clause, which describes what the line now does.
- **What a student sees.** On the class that was written, focus behaves exactly as before. After a sidebar move to another class while the call is out, focus is no longer pulled onto that other class's control. Nothing gets worse.
- **Test 7** (`ui_classes.rs`) changes as follows:
  - It pins the new line whole and fails if `if (next) { next.focus(); }` comes back.
  - Its other pins stay: `var held`, `var next`, exactly one `.focus()`, and no unguarded form.
  - Without the page change, the new `contains` assertion fails. The builder saw 13 of 14 pass with the test alone, then 14 of 14 after the fix.

### Findings
None.
