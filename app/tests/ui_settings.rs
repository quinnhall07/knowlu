//! v0.4.0 T16: the Settings frame (note §4 "Settings", §5; plan §5 T16, §7's `ui_settings.rs` rows, §6's
//! Settings table). Settings is one page, `#settings[/<section>]`, one column of sections; the frame
//! (`js/pages/settings.js`) draws Account, Membership, Grades, Appearance, About you, This computer and Data
//! and privacy itself, and hosts the carried sections other tasks register with `KnowluRouter.addSection`
//! (Sources T17, Your week T18, Status and the Updates row T19, the Report row T20). Every pin reads only
//! T16's own files (P3); the rows the other tasks render are `ui_cross::the_settings_rows_all_render`'s.
#[path = "support/ui_common.rs"]
mod ui_common;

use ui_common::*;

const JS: &str = "js/pages/settings.js";
const CSS: &str = "css/settings.css";

/// The page's script with its comments stripped: what a pin reads is what runs.
fn js() -> String { strip_comments(&read(JS)) }

/// The bodies of the named functions, joined: the code one pin reads.
fn bodies(js: &str, heads: &[&str]) -> String { heads.iter().map(|h| fn_body(js, h)).collect::<Vec<_>>().join("\n") }

fn prefs_code(js: &str) -> String {
    bodies(js, &["function loadPrefs(", "function prefsFill(", "function prefsConflict(", "function savePrefs(", "function offerPrefsUndo(", "function bindPrefs("])
}

fn ints_code(js: &str) -> String {
    bodies(js, &["function loadInterests(", "function intFill(", "function saveInterests(", "function offerIntUndo(", "function bindInterests("])
}

/// The lines of `code` that send a usage event.
fn ev_lines(code: &str) -> Vec<&str> { code.lines().filter(|l| l.contains("ui_event") || is_ev_call(l)).collect() }

/// M6: Settings reads `get_settings` and `settings_context` when it mounts, with `account_status`, `grades_status`,
/// `mail_status` and the profile (the preferences and the interests). `google_status` and `your_week` are read by the
/// sections that show them (T17, T18), mounted by the frame; nothing here is read at launch.
#[test]
fn settings_reads_get_settings_and_settings_context_on_mount() {
    let js = js();
    assert!(js.contains("KnowluRouter.add(\"settings\", { mount: mount, update: update, unmount: unmount });"), "Settings registers its route");
    let mount = fn_body(&js, "function mount(");
    for cmd in ["get_settings", "settings_context", "account_status", "grades_status", "mail_status"] {
        assert!(mount.contains(&format!("KnowluData.call(\"{cmd}\", {{}})")), "mount reads {cmd}");
    }
    assert!(mount.contains("loadPrefs()") && mount.contains("loadInterests()"), "mount reads the profile for About you");
    assert!(mount.contains("mountSlots("), "mount mounts the carried sections");
    let slots = fn_body(&js, "function mountSlots(");
    assert!(slots.contains("KnowluRouter.section(") && slots.contains(".mount("), "each carried section is found by name and mounted into its host");
    assert!(js.contains("var SLOTS = [\"sources\", \"week\", \"status\", \"updates\", \"report\"];"), "the five hosts the carried sections fill, in page order");
    assert!(!js.contains("\"google_status\"") && !js.contains("\"your_week\""), "the frame never asks Google or the week itself: their sections do (P4)");
    let un = fn_body(&js, "function unmount(");
    assert!(un.contains("SEQ += 1") && un.contains(".unmount("), "leaving Settings drops late answers and unmounts every section");
}

/// A2, pin 13's Settings half: Membership shows the real entitlement (status, plan, the period's end) and no
/// price, trial or trial length, anywhere in Settings' own files.
#[test]
fn membership_shows_no_price() {
    for f in [JS, CSS] {
        let code = if f.ends_with(".css") { strip_css_comments(&read(f)) } else { strip_comments(&read(f)) };
        let low = code.to_ascii_lowercase();
        assert!(!code.contains('$'), "{f}: a $ sign");
        /* "trial" as a word or a prefix of anything but the status code `trialing` (the cloud's word, never shown) */
        for (i, _) in low.match_indices("trial") {
            assert!(low[i..].starts_with("trialing"), "{f}: \"trial\" outside the status code trialing: {}", &low[i.saturating_sub(30)..(i + 30).min(low.len())]);
        }
        for banned in ["7-day", "seven days", "7 days", "14 days", "per month", "a month", "/month", "/mo", "per year", "12.99", "9.99", "69.99", "84.37", "6.49", "pell"] {
            assert!(!low.contains(banned), "{f}: {banned:?}");
        }
    }
    let js = js();
    let member = fn_body(&js, "function drawMember(");
    for field in ["a.status", "a.plan", "a.current_period_end", "a.needs_account"] {
        assert!(member.contains(field), "Membership reads account_status's {field}");
    }
    assert!(member.contains("\"tester\"") && member.contains("Free tester access"), "a comped account reads the tester line and has no subscription to manage");
    assert!(member.contains("set-portal") && member.contains(".hidden"), "the tester has no Manage subscription");
}

/// v0.4.1 T4 (note D9, D1): the plan words are the two keys billing writes, `four_weekly` and `yearly`, and the
/// retired `monthly` and `academic_year` have none, so a row carrying one reads as no plan (`drawMember`).
#[test]
fn plan_words_cover_every_plan_billing_can_write() {
    let js = js();
    let words = js.split("var PLAN_WORDS = {").nth(1).and_then(|s| s.split("};").next()).expect("settings.js needs `var PLAN_WORDS = { … };`");
    for (key, said) in [("four_weekly", "Every 4 weeks"), ("yearly", "Yearly")] {
        assert!(words.contains(&format!("{key}: \"{said}\"")), "PLAN_WORDS: {key} reads {said}");
    }
    for retired in ["monthly", "academic_year"] {
        assert!(!words.split(',').any(|w| w.trim().starts_with(&format!("{retired}:"))), "PLAN_WORDS: the retired {retired} has no word");
    }
    let member = fn_body(&js, "function drawMember(");
    assert!(member.contains("Object.prototype.hasOwnProperty.call(PLAN_WORDS, a.plan)"), "a plan without a word reads as none");
}

/// Review I1, I2: Membership says only what `account_status` carries. Every status the cloud can answer has its words
/// (`trialing` reads Active, an account with no subscription reads No subscription and has nothing to manage), a status
/// the table does not know reads neutral, never Active, and no date is called a renewal: a subscription cancelled at
/// the period's end stays `active` until it lapses, so the period's end is "Through <date>" for every status.
#[test]
fn membership_says_only_what_the_status_carries() {
    let js = js();
    let words = js.split("var STATUS_WORDS = {").nth(1).and_then(|s| s.split("};").next()).expect("settings.js needs `var STATUS_WORDS = { … };`");
    for (code, said) in [("active", "Active"), ("trialing", "Active"), ("none", "No subscription"), ("past_due", "Payment due"), ("canceled", "Ended")] {
        assert!(words.contains(&format!("{code}: \"{said}\"")), "STATUS_WORDS: {code} reads {said}");
    }
    let member = fn_body(&js, "function drawMember(");
    assert!(!member.contains(": \"Active\""), "a status the table does not know never falls back to Active: {member}");
    assert!(!js.contains("Renews") && !js.contains("renews"), "no date is called a renewal: the status cannot say a subscription renews");
    assert!(member.contains("\"Through \""), "the period's end reads Through <date>");
    assert!(member.contains("a.status === \"none\""), "no subscription has no Manage subscription");
}

/// v0.4.2: the period's end is an instant (the cloud's `timestamptz`, which `account_status` passes on as it came), said
/// on the student's own day. `periodEnd` hands the whole stamp to `KnowluFmt.parse`, which reads the instant in local
/// time, never its first ten characters: those are the UTC date, a day late for a student west of Greenwich near
/// midnight UTC. A stamp that does not parse says nothing.
#[test]
fn the_period_end_is_said_on_the_local_day() {
    let js = js();
    let end = fn_body(&js, "function periodEnd(");
    assert!(end.contains("KnowluFmt.parse(stamp)"), "the whole stamp is parsed: {end}");
    assert!(!end.contains(".slice(") && !end.contains(".substring(") && !end.contains(".substr("), "the stamp is never cut to its UTC date: {end}");
    assert!(end.contains("p ? KnowluFmt.date(p.d) : \"\""), "a stamp that does not parse says nothing: {end}");
}

/// D4: Appearance sets the three preferences through prefs.js (theme, the reading font, the text size) and
/// shows the stored choice; OpenDyslexic and Larger text are Settings preferences (D7).
#[test]
fn appearance_sets_the_three_prefs() {
    let js = js();
    let bind = fn_body(&js, "function bindAppearance(");
    for call in ["KnowluPrefs.setTheme(", "KnowluPrefs.setFont(", "KnowluPrefs.setText("] {
        assert!(bind.contains(call), "Appearance calls {call}");
    }
    let html = fn_body(&js, "function appearanceHtml(");
    for read in ["KnowluPrefs.theme()", "KnowluPrefs.font()", "KnowluPrefs.text()"] {
        assert!(html.contains(read), "the stored choice is shown: {read}");
    }
    for value in ["\"system\"", "\"light\"", "\"dark\"", "\"default\"", "\"dyslexic\"", "\"larger\""] {
        assert!(js.contains(value), "the choice {value}");
    }
    for label in ["Theme", "Reading font", "OpenDyslexic", "Text size", "Larger"] {
        assert!(html.contains(label) || js.contains(&format!("\"{label}\"")), "the label {label}");
    }
    assert!(html.contains("type=\"radio\""), "native radios: the arrow keys move between the choices");
    assert!(!js.contains("localStorage"), "Settings keeps nothing itself: prefs.js owns the six keys (D4)");
}

/// Re-homed (now: T16's own sections and the one way in; the other tasks' rows are `ui_cross`'s, P3). The page is a
/// route, reached from the sidebar and the tray (`KNOWLU_OPEN_SETTINGS`, the router's); `#settings/<section>` scrolls to
/// that section after the router's own scroll reset. The rows T16 draws, the controls it binds by id, and the
/// subscription button's own words, which `site/terms.html` and the cancel mails name.
#[test]
fn the_settings_panel_has_its_rows_and_one_way_in() {
    let js = js();
    for row in ["set-account", "set-member", "set-name", "set-vault", "set-backup", "set-autostart", "set-diag", "set-grades-hide", "set-prefs-sec", "set-ints", "set-policy", "set-delete"] {
        assert!(js.contains(&format!("id=\"{row}\"")), "the row #{row}");
    }
    for id in ["set-portal", "set-delete-1", "set-delete-2", "set-account-state"] {
        assert!(js.contains(&format!("id=\"{id}\"")), "the control #{id}");
    }
    assert!(js.contains("id=\"set-portal\">Manage subscription<"), "the button says Manage subscription, word for word");
    for sec in ["account", "membership", "grades", "appearance", "about", "computer", "data"] {
        assert!(js.contains(&format!("data-section=\"{sec}\"")), "the section {sec} can be routed to (#settings/{sec})");
    }
    /* each host by name (review M14): a slot drawn through slotHtml is named in pageHtml, the two inside a section's list
       are literal */
    let page = fn_body(&js, "function pageHtml(");
    for slot in ["sources", "week", "status"] {
        assert!(page.contains(&format!("slotHtml(\"{slot}\")")), "pageHtml draws the host for {slot}");
    }
    for slot in ["updates", "report"] {
        assert!(js.contains(&format!("data-slot=\"{slot}\"")), "a host for {slot}");
    }
    let mount = fn_body(&js, "function mount(");
    assert!(mount.contains("ctx.arg") && mount.contains("goSection("), "the route's section is shown");
    let go = fn_body(&js, "function goSection(");
    assert!(go.contains("data-section") && go.contains("scrollIntoView"), "goSection scrolls to the section");
    assert!(mount.contains("requestAnimationFrame(") || mount.contains("setTimeout("), "after the router resets #center's scroll");
    assert!(js.contains("\"switch_profile\""), "back to the picker");
    assert!(js.contains("c.profile_name"), "the profile label comes from settings_context, not a guess");
    assert!(!js.to_lowercase().contains("channel"), "there is one channel, so no row names one");
    for absent in ["set-slots", "set-timezone", "set-sources", "set-coursemap"] {
        assert!(!js.contains(absent), "{absent}: the timezone, the sources and the course map stay the wizard's; the update times are #set-times (v0.4.3 F-23)");
    }
    assert_eq!(js.matches(" data-id=\"").count(), js.matches(" data-kind=\"").count(), "a data-id without a data-kind");
    assert!(js.contains("<h1 class=\"page-h\">Settings</h1>"), "the page's title");
}

/// Re-homed: Hide grades is a switch whose state is `grades_status`'s `hidden`, saved through `set_settings`, and
/// Settings re-reads `grades_status` when it mounts.
#[test]
fn the_settings_panel_hides_grades_through_set_settings() {
    let js = js();
    assert!(js.contains("id=\"set-grades-hide\"") && js.contains("Hide grades") && js.contains("id=\"set-grades-hide-in\""), "the row and its switch");
    assert!(js.contains("role=\"switch\""), "a switch with its role");
    let bind = fn_body(&js, "function bindGrades(");
    assert!(bind.contains("\"set_settings\", { patch: { grades_hidden: "), "through set_settings, like the other rows");
    let draw = fn_body(&js, "function drawGrades(");
    assert!(draw.contains("g.hidden") && draw.contains("aria-checked"), "the switch shows grades_status's hidden");
    assert!(fn_body(&js, "function mount(").contains("KnowluData.call(\"grades_status\", {})"), "mounting Settings re-reads grades_status");
}

/// Re-homed: "How you like to work", read from `profile`, saved with `expected`; a conflict keeps the draft; a refusal
/// is said and the draft kept.
#[test]
fn settings_reads_and_saves_preferences() {
    let js = js();
    assert!(js.contains("id=\"set-prefs-ta\"") && js.contains("id=\"set-prefs-save\"") && js.contains("id=\"set-prefs-count\""), "a text box, a counter and its own Save");
    assert!(js.contains("Your preferences") && js.contains("How you like to work"), "the section and its part");
    for fact in ["600 characters", "one call", "keep them", "stays on this computer"] {
        assert!(js.contains(fact), "the copy keeps its fact: {fact}");
    }
    let p = prefs_code(&js);
    assert!(p.contains("KnowluData.call(\"profile\", {})"), "About you reads profile");
    assert!(p.contains("\"set_preferences\"") && p.contains("expected: PREFS.loaded"), "Save sends expected");
    assert!(p.contains("env.conflict") && p.contains("data-prefs-conflict") && p.contains("Your text is still here"), "a conflict keeps the draft");
    assert!(p.contains("KnowluKit.refusal("), "other refusals are said in the engine's words");
    assert!(fn_body(&js, "function mount(").contains("loadPrefs()"), "mounting Settings loads the preferences");
}

#[test]
fn no_settings_ui_event_carries_preferences_text() {
    let js = js();
    let p = prefs_code(&js);
    for e in ["ev(\"edit_started\", null, \"preferences\")", "ev(\"edit_committed\", null, \"preferences\")", "ev(\"edit_cancelled\", null, \"preferences\")"] {
        assert!(p.contains(e), "preferences events use object kind preferences: {e}");
    }
    for line in ev_lines(&p) {
        for bad in ["ta.value", "PREFS", "before", "after", "text", "expected", "draft", ".value"] {
            assert!(!line.contains(bad), "a usage event carries preferences text ({bad}): {line}");
        }
    }
}

#[test]
fn settings_offers_undo_for_preferences() {
    let js = js();
    let u = fn_body(&js, "function offerPrefsUndo(");
    assert!(u.contains("Saved") && u.contains("Undo") && u.contains("undoToast("), "a Saved, Undo toast");
    assert!(fn_body(&js, "function undoToast(").contains("10000"), "held ten seconds");
    assert!(u.contains("\"set_preferences\"") && u.contains("expected: after") && u.contains("text: before"), "undo's expected is the text profile returned after the save");
    let p = prefs_code(&js);
    assert!(p.contains("offerPrefsUndo(before, PREFS.loaded)"), "after is the re-read text");
    assert!(!u.contains(".value"), "never the text box's value");
}

/// T05's toast duration, adopted: the Saved, Undo toast is the kit's toast held ten seconds, one at a time (the last
/// one is removed when a new save lands), not a toast of Settings' own.
#[test]
fn the_undo_toast_is_the_kits_toast_held_ten_seconds() {
    let js = js();
    let u = fn_body(&js, "function undoToast(");
    assert!(u.contains("KnowluKit.toast(text, action, fn, false, 10000)"), "the kit's toast, ten seconds: {u}");
    assert!(u.contains("TOAST.parentNode.removeChild(TOAST)") && u.contains("TOAST = "), "one Saved toast at a time");
    assert!(!u.contains("createElement") && !u.contains("setTimeout("), "no toast of its own: {u}");
}

/// Re-homed: "Campus events", the four lists, read from `profile` and saved as four lists; the disclosure keeps every
/// fixed fact on its own line.
#[test]
fn settings_reads_and_saves_interests() {
    let js = js();
    for id in ["set-int-strong", "set-int-mild", "set-int-never", "set-int-clubs", "set-int-save", "set-int-note"] {
        assert!(js.contains(&format!("id=\"{id}\"")) || js.contains(&format!("\"{id}\"")) || js.contains("id=\"set-int-' + "), "{id}");
    }
    for label in ["Campus events", "Always show me", "Maybe", "Never show me", "Clubs I\u{2019}m in"] {
        assert!(js.contains(label), "the section keeps: {label}");
    }
    let n = js.find("var INT_NOTE = ").expect("the interests note is one constant");
    let note = &js[n..n + js[n..].find(";\n").expect("note end")];
    for fact in ["600", "one call", "each event it judges", "neither we nor the model\u{2019}s host keep", "stay on this computer"] {
        assert!(note.contains(fact), "the interests note keeps the disclosure: {fact}");
    }
    let p = ints_code(&js);
    assert!(p.contains("\"set_interests\"") && p.contains("strong:") && p.contains("mild:") && p.contains("never:") && p.contains("clubs:"), "Save sends the four lists");
    assert!(p.contains("KnowluKit.refusal("), "a refusal is said, the draft kept");
    assert!(fn_body(&js, "function mount(").contains("loadInterests()"), "mounting Settings loads the lists");
}

#[test]
fn no_settings_ui_event_carries_interests_text() {
    let js = js();
    let p = ints_code(&js);
    for e in ["ev(\"edit_started\", null, \"interests\")", "ev(\"edit_committed\", null, \"interests\")", "ev(\"edit_cancelled\", null, \"interests\")"] {
        assert!(p.contains(e), "interests events use object kind interests: {e}");
    }
    for line in ev_lines(&p) {
        for bad in ["value", "INT", "before", "after", "lists", "draft", "strong", "clubs"] {
            assert!(!line.contains(bad), "a usage event carries interests text ({bad}): {line}");
        }
    }
}

#[test]
fn settings_offers_undo_for_interests() {
    let js = js();
    let u = fn_body(&js, "function offerIntUndo(");
    assert!(u.contains("Saved") && u.contains("Undo") && u.contains("undoToast("), "a Saved, Undo toast, held ten seconds");
    assert!(u.contains("\"set_interests\"") && u.contains("before.strong") && u.contains("before.clubs"), "undo sends the four lists held before the save");
}

#[test]
fn interests_are_read_only_when_not_editable() {
    let js = js();
    let p = ints_code(&js);
    assert!(p.contains("interests_editable"), "the page reads the flag");
    assert!(p.contains("readOnly") && p.contains("set-int-save"), "the lists lock and Save is disabled");
    assert!(js.contains("Knowlu can only edit a list written on one line"), "D10's reason is shown");
}

/// Re-homed: Delete my data's first press shows the confirm, with the forwarding sentence added while a mailbox is
/// connected (or `mail_status` could not say).
#[test]
fn delete_my_data_confirm_adds_the_forwarding_sentence() {
    let js = js();
    assert!(js.contains("If Knowlu cannot turn forwarding off, your mail keeps going to Knowlu's address and is deleted unread; you can turn it off in your mail settings."));
    let ask = fn_body(&js, "function askDelete(");
    assert!(ask.contains("This deletes your vault, your backups, your account and everything we hold. It cannot be undone."));
    assert!(ask.contains("mailDeleteSentence("), "the sentence is added to the first press's confirm");
    let sentence = fn_body(&js, "function mailDeleteSentence(");
    assert!(sentence.contains("mailboxes") && sentence.contains("EM_FORWARD_SENTENCE"), "added when mail_status lists a mailbox or could not answer");
    let del = fn_body(&js, "function deleteAll(");
    assert!(del.contains("KnowluData.call(\"delete_my_data\", {})") && del.contains("Deleted. Knowlu will close."), "the second press deletes, and says so");
}

/// Re-homed: a saved email sign-in that could not be deleted is named every time Settings opens, from `mail_status`.
#[test]
fn a_failed_profile_delete_is_named_until_it_succeeds() {
    let js = js();
    let draw = fn_body(&js, "function drawMail(");
    assert!(draw.contains("s.profile_delete_pending"), "read from mail_status");
    assert!(js.contains("could not be deleted from this computer yet"));
    assert!(fn_body(&js, "function mount(").contains("KnowluData.call(\"mail_status\", {})"), "every time Settings opens");
}

/// R2-1, `settings_starts_nothing_new_while_the_update_is_owed`'s Settings half: Delete my data stays free while the
/// privacy update is owed. Its two controls are never start controls and read no owed flag.
#[test]
fn delete_stays_free_while_owed() {
    let js = js();
    for line in js.lines().filter(|l| l.contains("set-delete-1") || l.contains("set-delete-2")) {
        for bad in ["KnowluKit.owed", "owedHtml", "data-start", "isOwed"] {
            assert!(!line.contains(bad), "a delete control reads the owed flag ({bad}): {}", line.trim());
        }
    }
    for head in ["function askDelete(", "function deleteAll("] {
        let b = fn_body(&js, head);
        assert!(!b.contains("isOwed") && !b.contains("KnowluKit.owed"), "{head} never waits for consent");
    }
    assert!(!js.contains("data-start"), "the frame draws no start control: those are the sources' and Status's (T17, T19)");
}

/// v0.4.2 F-24: the Vault row's *Open folder* sits beside the path, with Copy, and calls `open_vault_folder` with no
/// argument (the command opens the folder the console was launched on; the page never sends a path). A refusal is the
/// command's own sentence, said in the row's note in the error style (`st-bad`), never a toast; a press clears the
/// last one first, and a success says nothing (the folder's window is the answer).
#[test]
fn the_vault_row_opens_its_folder_and_says_a_refusal_in_the_row() {
    let js = js();
    let html = fn_body(&js, "function computerHtml(");
    let at = html.find("id=\"set-vault\"").expect("the Vault row");
    let row = &html[at..at + html[at..].find("</li>").expect("the Vault row ends")];
    assert!(row.contains("<button class=\"obtn\" type=\"button\" id=\"set-vault-open\">Open folder</button>"), "Open folder is a quiet button in the Vault row: {row}");
    assert!(row.contains("<p class=\"st-hint\" id=\"set-vault-note\" role=\"status\"></p>"), "the row has its own note, like Profile name's: {row}");
    let open = row.find("id=\"set-vault-open\"").unwrap();
    let path = row.find("id=\"set-vault-path\"").unwrap();
    let copy = row.find("id=\"set-vault-copy\"").unwrap();
    assert!(path < open && open < copy, "beside the path, before Copy: {row}");
    let click = fn_body(&js, "function onClick(");
    let at = click.find("closest(\"#set-vault-open\")").expect("onClick handles #set-vault-open");
    let arm = &click[at..at + click[at..].find("return;\n").expect("the arm ends")];
    assert!(arm.contains("KnowluData.call(\"open_vault_folder\", {})"), "the command, with no argument: {arm}");
    assert!(arm.contains("say(byId(\"set-vault-note\"), \"\")"), "a press clears the last refusal: {arm}");
    assert!(arm.contains("say(byId(\"set-vault-note\"), KnowluKit.refusal(r), true)"), "a refusal is said in the row, in the error style: {arm}");
    assert!(arm.contains("!r || !r.ok"), "only a refusal is said: {arm}");
    assert!(!arm.contains("KnowluKit.toast("), "the row says it, not a toast: {arm}");
    assert!(!arm.contains("CONTEXT") && !arm.contains("vault:") && !arm.contains("path"), "the page sends no path: {arm}");
}

/// The `set-*` half of `every_control_this_task_added_is_in_the_markup_and_named_by_the_page` (plan §7): each control is
/// in the markup and named by the code that binds it, and no id is drawn twice.
#[test]
fn every_settings_control_is_in_the_markup_and_named_by_the_page() {
    let raw = read(JS);
    let js = strip_comments(&raw);
    for id in ["set-account-state", "set-portal", "set-delete-1", "set-delete-2", "set-delete-note", "set-name-save", "set-vault-copy", "set-vault-open", "set-vault-note", "set-switch", "set-bdir-pick", "set-backup-now", "set-autostart-in", "set-diag-copy", "set-prefs-cancel", "set-int-cancel"] {
        assert!(js.contains(&format!("id=\"{id}\"")), "the markup has #{id}");
        let named = js.matches(&format!("byId(\"{id}\")")).count() + js.matches(&format!("closest(\"#{id}\")")).count();
        assert!(named >= 1, "the code names #{id} (byId or closest)");
    }
    let mut ids: Vec<&str> = js.match_indices("id=\"").map(|(i, _)| js[i + 4..].split('"').next().unwrap_or("")).filter(|s| !s.is_empty() && !s.contains('\'')).collect();
    ids.sort_unstable();
    let before = ids.len();
    ids.dedup();
    assert_eq!(before, ids.len(), "settings.js draws a duplicate id");
}

/// Review M15: every page's stylesheet shares one document, so Settings' choice list is scoped to the page.
#[test]
fn settings_css_scopes_every_selector() {
    let css = strip_css_comments(&read(CSS));
    let mut seen = 0;
    for (i, _) in css.match_indices(".opts") {
        seen += 1;
        assert!(css[..i].ends_with(".st "), "a bare .opts selector: {}", css[i..].lines().next().unwrap_or(""));
    }
    assert!(seen >= 1, "the choice list is styled as .st .opts");
}

// ---- v0.4.3 T13: read times, the new source rows, the update times and Export -------------------------------------
// These pins read `carried/sources.js` as well as the frame: the v0.4.3 note (`docs/specs/2026-12-01-v043-shown-design.md`)
// gives T13 this file for both.

const SOURCES: &str = "js/carried/sources.js";

/// Note D4, "Where it shows": Blackboard keeps its read time (`grades_status.fetched_at`), and each mailbox row gains
/// "Last message …" from the service's `last_received_at`, said by fmt.js in local 12-hour time; a stamp that does not
/// parse shows no line, and the stamp itself is never shown.
#[test]
fn t13_todays_source_rows_carry_their_read_times() {
    let js = strip_comments(&read(SOURCES));
    assert!(fn_body(&js, "function drawGrades(").contains("KnowluFmt.read(s.fetched_at)"), "Blackboard keeps its time");
    let row = fn_body(&js, "function mailBoxHtml(");
    assert!(row.contains("lastMessageText(m.last_received_at)"), "each mailbox row reads last_received_at: {row}");
    assert!(row.contains("h(last)"), "the line goes through h(): {row}");
    assert!(!row.contains("h(m.last_received_at)"), "the stamp itself is never shown: {row}");
    let text = fn_body(&js, "function lastMessageText(");
    assert!(text.contains("\"Last message \""), "the line reads Last message <when>: {text}");
    for f in ["KnowluFmt.parse(", "KnowluFmt.clock(", "KnowluFmt.date(", "KnowluFmt.day("] {
        assert!(text.contains(f), "the time is said by fmt.js ({f}): {text}");
    }
    assert!(text.contains("if (!p) { return \"\"; }"), "a stamp fmt.js cannot read shows no line: {text}");
    assert!(!text.contains("new Date("), "no parse of its own: {text}");
}

/// Note D4: one plain row for each source `source_reads` names (zyBooks and VHL when enabled, each calendar feed with an
/// address, the school's feed), read when Settings opens and never on the poll. A row is a name and its read time and
/// nothing else: no control, no connected state, nothing shown as coming. The page draws exactly the rows the answer
/// holds, so a source the config does not name has none; zyBooks and VHL are keyed by their run step's name (`data-src`),
/// which v0.4.4's site rows reuse. Labels name no school.
#[test]
fn t13_each_configured_source_has_one_plain_row() {
    let js = strip_comments(&read(SOURCES));
    let markup = fn_body(&js, "function sectionHtml(");
    assert!(markup.contains("id=\"set-src-reads\""), "the rows' host is in the section: {markup}");
    for name in ["zyBooks", "VHL", "School feed", "Personal calendar"] {
        assert!(!markup.contains(name), "no row is drawn before the answer, so no source the config does not name gets one ({name})");
    }
    assert_eq!(js.matches("KnowluData.call(\"source_reads\", {})").count(), 1, "one read of source_reads");
    assert!(fn_body(&js, "function loadReads(").contains("KnowluData.call(\"source_reads\", {})"), "loadReads asks source_reads");
    assert!(fn_body(&js, "function mount(").contains("loadReads()"), "Settings asks when it opens");
    let reg = &js[js.find("KnowluRouter.addSection(\"sources\",").expect("the section registers")..];
    let update = reg.split("update: ").nth(1).and_then(|s| s.split('\n').next()).expect("the section's update");
    assert!(!update.contains("loadReads") && !update.contains("source_reads"), "never on the poll: {update}");
    let draw = fn_body(&js, "function drawReads(");
    assert!(draw.contains("r.sources.map(readRowHtml).join(\"\")"), "one row per entry of the answer, and only those: {draw}");
    let row = fn_body(&js, "function readRowHtml(");
    assert!(row.contains("data-src=\"' + h(r.id) + '\""), "a row is keyed by its source's id (the run step's name): {row}");
    assert!(row.contains("KnowluFmt.read(r.last_read)") && row.contains("Not read in the last 14 days"), "its read time, or none in 14 days: {row}");
    for bad in ["<button", "<input", "<select", "<a ", "data-start", "KnowluKit.owed", "disabled", "switch", "Connect", "Coming", "coming"] {
        assert!(!row.contains(bad), "a source row carries no control or state ({bad}): {row}");
    }
    let label = fn_body(&js, "function readLabel(");
    for (key, said) in [("zybooks", "zyBooks"), ("vhl", "VHL"), ("lms", "School feed"), ("google", "Google Calendar"), ("personal", "Personal calendar")] {
        assert!(label.contains(key) && label.contains(said), "{key} reads {said}: {label}");
    }
    let low = label.to_ascii_lowercase();
    for school in ["university", "college", "campus"] {
        assert!(!low.contains(school), "no label names a school ({school}): {label}");
    }
}

/// F-23 plan, step 5: the update-times row shows the times `update_times` reads from the file, even ones a save would
/// refuse; Save sends the whole new list to `set_update_times`; the engine's refusal is said under the row in its own
/// words, and nothing on the page decides what is allowed; a save says "Saved. Knowlu updates at …", each time said by
/// fmt.js in local 12-hour time. The row is the frame's, in This computer: the times live in `config/`, which never
/// syncs.
#[test]
fn t13_the_update_times_row_reads_saves_and_says_a_refusal() {
    let js = js();
    let html = fn_body(&js, "function computerHtml(");
    let at = html.find("id=\"set-times\"").expect("the update-times row is in This computer");
    let row = &html[at..at + html[at..].find("</li>").expect("the row ends")];
    assert!(row.contains("Plan updates"), "the row's label: {row}");
    assert!(row.contains("id=\"set-times-in\"") && row.contains("id=\"set-times-save\""), "the inputs' host and Save: {row}");
    assert!(row.contains("id=\"set-times-note\" role=\"status\""), "the row's own note: {row}");
    let inputs = fn_body(&js, "function timesInputsHtml(");
    assert!(inputs.contains("type=\"time\"") && inputs.contains("Math.max(3, times.length)"), "three time fields, or one per time the file holds: {inputs}");
    // Review M1/M4: a time field shows "" for anything it cannot hold, and Save sends only filled fields, so a time
    // such as "7:30" or "24:00" would be dropped unnamed. A one-digit hour is padded; any other value a time field
    // cannot hold is drawn as a text field holding it, so Save sends it back and the engine refuses it by name.
    assert!(inputs.contains("if (t.length === 4 && /^\\d:\\d\\d/.test(t)) { t = \"0\" + t; }"), "a one-digit hour is padded: {inputs}");
    assert!(inputs.contains("type=\"text\" data-time") && inputs.contains("value=\"' + h(t) + '\""), "a time the field cannot hold is kept in a text field: {inputs}");
    assert!(inputs.contains("if (t && !(t.length === 5 && /^([01]\\d|2[0-3]):[0-5]\\d/.test(t))) {"), "only a time a time field can hold is drawn as one: {inputs}");
    assert!(fn_body(&js, "function mount(").contains("loadTimes()"), "Settings reads the times when it opens");
    let load = fn_body(&js, "function loadTimes(");
    assert!(load.contains("KnowluData.call(\"update_times\", {})"), "read from update_times: {load}");
    let save = fn_body(&js, "function saveTimes(");
    assert!(save.contains("KnowluData.call(\"set_update_times\", { times: times })"), "the whole list is sent: {save}");
    assert!(save.contains("say(byId(\"set-times-note\"), KnowluKit.refusal(r), true)"), "a refusal is said under the row, in the engine's words: {save}");
    assert!(save.contains("\"Saved. \" + timesSentence(r.times)"), "a save says what Knowlu now runs: {save}");
    assert!(!save.contains("KnowluKit.toast("), "said in the row, not a toast: {save}");
    for rule in ["three hours", "180", "> 3", ">= 3", "length > ", "24:00", "23:59"] {
        assert!(!save.contains(rule), "the page decides nothing about what a save accepts ({rule}): {save}");
    }
    let sentence = fn_body(&js, "function timesSentence(");
    assert!(sentence.contains("\"Knowlu updates at \""), "the sentence: {sentence}");
    let clock = fn_body(&js, "function timeText(");
    assert!(clock.contains("KnowluFmt.parse(\"2000-01-01T\" + t)") && clock.contains("KnowluFmt.clock("), "each time said by fmt.js: {clock}");
    assert!(clock.contains(": String(t)"), "a time fmt.js cannot read is shown as the file holds it: {clock}");
    let click = fn_body(&js, "function onClick(");
    assert!(click.contains("closest(\"#set-times-save\")) { saveTimes(); return; }"), "Save is bound: {click}");
    for line in js.lines().filter(|l| l.contains("set-times")) {
        assert!(!line.contains("data-start") && !line.contains("KnowluKit.owed"), "changing the times starts nothing: {}", line.trim());
    }
}

/// Note D7: Export asks for a folder with the console's own picker (`pick_folder`, as Backup folder's Choose does), then
/// calls `export_vault` with it; This computer then says "Exported to <path>", or the refusal in the row. A cancelled
/// picker does nothing.
#[test]
fn t13_export_picks_a_folder_and_says_exported_to() {
    let js = js();
    let html = fn_body(&js, "function computerHtml(");
    let at = html.find("id=\"set-export\"").expect("the Export row is in This computer");
    let row = &html[at..at + html[at..].find("</li>").expect("the row ends")];
    assert!(row.contains("id=\"set-export-go\"") && row.contains("id=\"set-export-note\" role=\"status\""), "the button and the row's note: {row}");
    let backup = html.find("id=\"set-backup\"").expect("the Backup folder row");
    assert!(backup < at, "Export sits after Backup folder: {html}");
    let ex = fn_body(&js, "function exportVault(");
    let pick = ex.find("KnowluData.call(\"pick_folder\", { title: ").expect("the console's folder picker");
    let call = ex.find("KnowluData.call(\"export_vault\", { dest: p.path })").expect("export_vault with the picked folder");
    assert!(pick < call, "the folder first: {ex}");
    assert!(ex.contains("if (!p || !p.path) {"), "a cancelled picker does nothing: {ex}");
    assert!(ex.contains("\"Exported to \" + r.path"), "the row says where: {ex}");
    assert!(ex.contains("KnowluKit.refusal(r), true"), "a refusal is said in the row: {ex}");
    assert!(fn_body(&js, "function onClick(").contains("closest(\"#set-export-go\")) { exportVault(); return; }"), "Export is bound");
    for id in ["set-times-save", "set-export-go", "set-export-note", "set-times-note"] {
        let named = js.matches(&format!("byId(\"{id}\")")).count() + js.matches(&format!("closest(\"#{id}\")")).count();
        assert!(named >= 1, "the code names #{id}");
    }
}
