FAIL

# Review: v0.4.10 relay re-cut plan, round 2 of 2

**Document:** `docs/plans/2026-12-02-v0410-relay-recut-plan.md` (untracked, round 1 applied), on `docs/v0410-relay-recut`
at `98d918b9`.
**Round 1:** `docs/reports/2026-12-02-v0410-relay-recut-review.md` (FAIL: C1, I1 to I9, M1 to M11).
**Reviewer:** `reviewer` (Opus 5.5), spec/plan mode, last round. Nothing was edited but this file.

**Verdict: FAIL, on three Important findings, all fixable as text with no third round.** All 21 round-1 findings are
closed. Round 2 finds three new Important gaps:
- N1: a token captured in a step's own reply can still reach the cloud.
- N2: nothing on the wire lets T10 tell a refused check from one that could not run.
- N3: U10's read cannot settle what VHL's `refused` looks like.

It also finds four Minor ones. Each fix is a sentence or a test line in one task. The controller can apply them and
dispatch T0 without another review round. Nothing else in the plan needs reopening.

## The pre-flight, spot-checked again

52 cites were opened in this worktree, and all 52 hold:
- **engine:** `coursework.rs:542, 588, 893-906, 945, 976, 1052-1053, 1602-1603, 1678, 1696, 1757-1770, 1791-1798, 1831,
  1848, 1923, 1936, 1979`; its tests at `:3156, 3396, 3483, 3524, 3560, 3610, 3865, 3900, 3938, 4047, 4109, 4167,
  4189, 4229, 4239, 4707, 4786, 4793`.
- **the two readers:** every §9.1 and §9.2 test line in `zybooks.rs` (44) and `vhl.rs` (40), recounted name by name;
  `zybooks.rs:661-688`.
- **other engine files:** `write.rs:472`; `ids.rs:255-267`; `completion.rs:57-62`; `main.rs:115, 131-145`;
  `entitlement_gate.rs:35, 314`.
- **app:** `scheduler.rs:520, 529, 538, 541-550, 973, 989`; the 12 `slot_argv(` calls in `app/tests/scheduler.rs`;
  `account.rs:32, 1740-1743`; `app/tests/account.rs:1061, 1077-1078`; `onboarding.rs:74-85, 95`.
- **cloud:** `handler.ts:187-189`; `handler_test.ts:57, 98, 127, 155`; `parse_zybooks_test.ts:46, 51, 55, 64, 81, 95,
  117, 153, 162`; `parse_vhl_test.ts:32, 37, 44, 52, 60, 70`; `parse_vhl.ts:15, 91-134`; the 9/8/5 Deno counts.
- **design:** `:9-15, 47-56, 93-180, 424-430, 444-450, 632-661`.
- **other documents:** `CLAUDE.md:78, 91, 122-124, 130-140, 155, 204`; `VISION.md:186`; `HANDOFF.md:25-30, 38-43,
  587-597`; `roadmap:1519-1527`; the v0.4.4 plan `:75-77, 296-305, 574-577`; the v0.4.7 plan `:89, 321-323`; the
  sources spec `:502, 529, 538-541, 622`; the parked note `:23-24`.
- **published pages:** `site/privacy.html:65, 83-84, 117, 227`; `site/terms.html:69, 74`.

The plan's head says the move to `cbe4b683` was "not re-checked by the author". It is now checked:
`git diff --name-only 98d918b9 cbe4b683` touches only `billing-checkout`, `stripe-webhook`, `cloud/supabase/README.md`
and reports. It adds no migration, so P17's stamp still holds.

## Round 1, closed

| Finding | Closed by | Checked against |
|---|---|---|
| C1 token in `final_url` | §6.2 `shape` scrubs `final_url`, every `redirects[].location` and every header value; T1 tests a capture in the URL; T5's `a_login_never_leaves_the_device` is named in §10 and §13 | design `:146-152`, `:447-448`. See N1 for the case it still leaves |
| I1 Fable | The head's map is the dispatched one; W11 and question 11 keep it as an ask | `CLAUDE.md:122-124`, `:130-136`, `:155` |
| I2 ledger | One row per R4-1 to R4-21, R2-a, R3-a to R3-c, each with a task and a test; R4-15 and R4-17's lifetimes are live, with the reason | design `:636-660`. R5-a is still absent (N5) |
| I3 markers | P9's paused line holds `session invalid`; T9a's lines hold `the service is unavailable` and `fetch failed`; T7b, T8a and T8b read the markers as text | `coursework.rs:1757-1770` (both phrases are markers) |
| I4 `refused` | P10 narrows `refused` to the sign-in's own rejection; §9.1, T8a and T8b pin each branch | sources spec `:539-541`; `vhl.rs:1117-1194`. See N3 |
| I5 T7 order | T7a in wave 1, T7b after T6 in wave 2; a missing export is a stop | design `:466-482` |
| I6 slug | T9c builds the guard test first; stop 10 is retired; U9 is settled | `coursework.rs:542`, `:588`, `:893`; `write.rs:472`; `ids.rs:255-267`. The cloud's slugs (`parse_zybooks.ts:183`, `parse_vhl.ts:134`) never hold `/`, `\` or `..`, so the guard refuses no row the cloud makes today |
| I7 live proof | §11 step 0 builds the vault through the app; steps 1 and 2 require a note per site and an observed `relay_runs` row | — |
| I8 `forget` race | `forget` writes a marker; `save` writes only an unchanged file; T3 tests open, forget, save | The window left between re-read and write is stated, and T3 must report on it. Acceptable |
| I9 T9 size | T9a to T9d, each with its own review | — |
| M1 to M11 | Each applied as "What round 1 changed" says | M5: the neighbour test passes `""` as the target, `app/tests/account.rs:1077-1078`. M9: §3.1 says that `integrator` rebases |

## The dispatch's checks

- **A login never leaves the device.** The test is named (T5, `a_login_never_leaves_the_device`). One case is still
  open (N1).
- **`coursework` exits 0; an empty parse is a failure.** Yes: P12, T9a, `handler.ts:187-189` under T6's unedited
  tests, and the markers (I3).
- **The engine gates itself.** Yes. `entitle.rs` and `entitlement_gate.rs` are not edited, and `/relay` is gated
  server-side.
- **Transport, never judgment.** Yes. No model is called anywhere.
- **Contract-list ownership.** Yes. Only T2 and T13 (`contract-engineer`) touch `site_table.rs`. Stop 3 lists the whole
  list, and every other listed file is "named and not edited".
- **Loopback-only tests.** Yes: T4, T5 and the Deno `--allow-net=127.0.0.1` suites.
- **Nothing designed beyond the signed design.** Every addition is put to Quinn as a question: P10 and P11 (Q9), P22
  (Q12) and the `system` field (Q8). The narrowing of `refused` sits inside Q2.
- **The ledger covers the signed design.** Yes, except R5-a (N5).
- **The deleted readers' coverage is replaced.** Yes. All 84 tests have a successor row, and the byte-for-byte loss is
  stated (§9.2).
- **No single-user assumption.** None found.
- **Task size.** Each task is one reviewable diff.
- **Roles.** Each matches the dispatched map, and nothing delegated runs on Fable. See N7 for T9d.
- **Quinn's rulings.** Applied as given: the four steers, B2's "Precise now, short bump later", and A and C built on
  rulings. Nothing ruled is re-asked, except possibly Q11 (For Quinn).

## New findings

### Important

**N1. A token captured in a step's own reply is not among the secrets `shape` scrubs.**
- **Where:** §6.2's `relay::reply::shape` row ("`Filled`'s secrets (each login half and each capture that was filled
  in)"); T5's `a_login_never_leaves_the_device`.
- **What it conflicts with:** C5-D5 (design `:53`). The design's own text scrubs `Filled::secrets`, which are the
  values put into the request (design `:164-171`). The capture a step takes from its own reply is not one of those, and
  it is redacted only at its JSON pointer.
- **Failure scenario:** zyBooks' sign-in answers 200 with `session.auth_token` at the pointer, and the same token also
  in a response header or a second body field. The pointer copy is replaced. The header value and the second copy are
  scrubbed only against the email and the password, so `POST /relay` carries a live bearer token. T5's test is written
  to "fill all three", and its builder can satisfy that by echoing the marker only on the steps that fill it. The test
  passes, and the leak ships.
- **Fix:**
  - In §6.2, the secrets `shape` scrubs also include every capture this step takes, in every form `scrub` knows. The
    pointer copy is still replaced by re-serialising.
  - T5's test echoes the capture marker on the capturing step's own reply too: in a header, in a second body field,
    in a `Location` and in `final_url`.
  - T1 gains one unit case for the same thing.

**N2. Discovery's `done` carries no outcome, so T10 cannot tell a refused check from one that could not run.**
- **Where:** §6.1's discovery row (`{zybooks, vhl, errors}`, "today's printed shape"); T10's three save cases; P9's
  second bullet.
- **What it conflicts with:** today `errors` is free text, `"zybooks: {err}"` and `"vhl: {err}"`
  (`coursework.rs:1647`, `:1669`). Under the relay the cloud composes those lines. T10 must decide "refused, keep the
  item" against "could not run, clear it", and §6 fixes no field to decide it with. §6 also says a task that must change
  a row stops.
- **Failure scenario:**
  1. T7b, T8a and T8b are built, reviewed and put on staging with discovery's `done` as §6.1 has it.
  2. At wave 4, T10 cannot write its "refused leaves it" test against a structured answer, so it stops. Wave 2 is then
     reopened for a field.
  3. Or the builder string-matches the cloud's error text instead. Then the next wording change in a site plan, a
     cloud-only deploy, silently flips the pause's exit:
     - a network failure keeps a correct login paused;
     - or a refused password clears the item, and the next slot tries the wrong password again.
- **Fix:**
  - Discovery's `done` also carries `outcomes` (P10's three words), made by T7b, T8a and T8b and tested there.
  - T10 reads only that field.
  - §6.1's row says so.

**N3. U10, as T0 settles it, cannot show what VHL's `refused` looks like.**
- **Where:** P10 ("VHL serving its login form again in answer to the form post"); T8b; §16 U10; T0 item 8.
- **What it conflicts with:**
  - U10 is settled by copying v0.4.4's C18. C18 records "only the error lines" (v0.4.4 plan `:296-305`).
  - For VHL that line is `no data-schools-payload on the post-login page (login rejected, or the form/page shape
    changed)` (`vhl.rs:509-512`), which is the same text for both causes.
  - The evidence that VHL re-serves its login form is one test comment from the Python port (`vhl.rs:1118-1119`).
- **Failure scenario:** VHL answers a wrong password with an error page that holds no `user_session` form. T8b, built to
  P10, calls that `failed`, so no heads-up is raised and nothing pauses. Every slot, twice a day, signs in to VHL with
  the wrong password, which is the lockout question 2 exists to prevent. The student sees only a runner-log line. §11
  step 5 would catch it, but only if Quinn says yes to question 10.
- **Fix:**
  - T0 item 8 records, from C18's one wrong-password read, whether VHL's answer holds the `user_session` form and its
    HTTP status. That is a structural fact and holds no secret.
  - If the form is absent, T8b's `refused` is redefined to the page that was seen, before T8b is dispatched. Add this
    as a stop in §12.

### Minor

**N4. A missing or unknown `outcomes` entry has no defined meaning on the device** (T9b).
- **Scenario:** a cloud deploy omits `outcomes` for VHL, or sends `"refuse"`. T9b's builder picks a meaning. If it
  picks `Refused`, a typo in a cloud plan pauses every student's VHL.
- **Fix:** an absent or unknown outcome is `Failed`, with one marked warning, and T9b tests both cases.

**N5. R5-a is not in §10's ruling table** (design `:661`: C5 "replacing the on-device fetchers, after C3′ and before
C4 and the pilot").
- **Scenario:** at C4, `contract-reviewer` finds no row for the one ruling Draft E amends, so it cannot tell whether
  T12 merging before question 6 is answered is allowed.
- **Fix:** add the row. The task is T12. The tests are T11's scan and T12's count. It is changed by Draft E (§5.2) and
  held by question 6.

**N6. T2's pin scans only `engine/src/relay/`, so the crate-private entry that takes the check can be called from
anywhere in the crate** (P5; T2 pin 1).
- **Scenario:** a later change in `coursework.rs` calls that entry with `|_, _| true` to get a test past the allow-list.
  If it is used outside a test, a login can go to any host. T2 still passes, because it reads only `relay/`.
- **Fix:** the entry is `#[cfg(test)]` or `pub(in crate::relay)`. T2 also pins that no file outside
  `engine/src/relay/` names it.

**N7. T9d sets where the sealed sign-ins live, at medium effort, and no test checks the value** (T9d; the map's "high
where a silent error could leak a credential").
- **Why it matters:** the kept zyBooks token is password-equivalent (C5-D5).
- **Scenario:** `slot_argv` passes a vault-relative `sessions` folder. The sealed files then sit in the vault, against
  C5-D4. T9d's test still passes, because it checks only that the flag is present.
- **Fix:** T9d's test asserts the value is exactly `<data_dir>/sessions` and not under the vault. Either that, or T9d
  runs at high effort.

## For Quinn

- **Question 11, Fable for delegated work this week** (carried from round 1). Your rule of 2026-12-01 is already
  recorded (`CLAUDE.md:122-124`: "Every delegated agent runs on Opus 5.5 or below"), and the "fable reset" line is
  recorded nowhere. **Recommendation:** the 2026-12-01 rule holds, and question 11 is dropped from the plan unless you
  want to change it. It changes nothing the plan builds.
- The plan's other twelve questions are worded correctly and need no change from this review. Questions 6, 9 and 12
  hold work. Answering 9 and 12 before wave 3 keeps the lane moving.
