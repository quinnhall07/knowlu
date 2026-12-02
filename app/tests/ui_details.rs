//! T14, Details (v0.4.0 note §5 "Task drawer", plan §5 T14): pins on `js/carried/details.js` and
//! `css/details.css`. The drawer's re-homed tests keep their names (plan §7 group "drawer") and read the
//! new file. Red first: against T5's placeholder every test here fails. v0.4.7's three pins on Open (spec
//! `2026-12-02-open-on-a-task-design.md` D10, plan T1a) are red until that release's T8.

#[path = "support/ui_common.rs"]
mod ui_common;

use ui_common::*;

fn details_js() -> String { strip_comments(&read("js/carried/details.js")) }

/// The names in a one-line `var NAME = [...]` (or `pub const NAME: [&str; N] = [...]`) list.
fn list_after(text: &str, head: &str) -> Vec<String> {
    let at = text.find(head).unwrap_or_else(|| panic!("no {head}"));
    let open = at + text[at..].find("= [").unwrap_or_else(|| panic!("{head} is not a list")) + 3;
    let close = open + text[open..].find(']').unwrap();
    text[open..close].split(',').map(|s| s.trim().trim_matches('"').to_string()).filter(|s| !s.is_empty()).collect()
}

/// Every `ev(` line of `js`, trimmed.
fn ev_lines(js: &str) -> Vec<&str> { js.lines().filter(|l| is_ev_call(l)).map(str::trim).collect() }

fn is_ident_byte(b: u8) -> bool { b.is_ascii_alphanumeric() || b == b'_' || b == b'$' }

/// The offset of each `.<field>` property read in `code` (never `.<field>_more`).
fn reads_of(code: &str, field: &str) -> Vec<usize> {
    let pat = format!(".{field}");
    let b = code.as_bytes();
    code.match_indices(&pat)
        .map(|(i, _)| i)
        .filter(|&i| {
            let after = b.get(i + pat.len()).copied().unwrap_or(b' ');
            i > 0 && !is_ident_byte(after) && (is_ident_byte(b[i - 1]) || b[i - 1] == b']' || b[i - 1] == b')')
        })
        .collect()
}

/// The text before the read at `at` on its line, with the object it reads from (`n`, `CUR.note`) taken off.
fn before_read(code: &str, at: usize) -> &str {
    let line_start = code[..at].rfind('\n').map_or(0, |i| i + 1);
    code[line_start..at].trim_end_matches(|c: char| c.is_ascii_alphanumeric() || "_$.[]".contains(c))
}

/// True when the `.<field>` read at `at` only tests it: `!x.f`, `x.f ? … : …`, or a whole term of an `if (…)`
/// condition (one that starts right after `if (`, `&&` or `||`; `if (f(x.f))` passes the value on).
fn read_is_a_check(code: &str, at: usize, field: &str) -> bool {
    let pre = before_read(code, at);
    let line_end = at + code[at..].find('\n').unwrap_or(code.len() - at);
    let post = code[at + 1 + field.len()..line_end].trim_start();
    let ternary = post.starts_with('?') && !post.starts_with("?.") && !post.starts_with("??");
    let term = pre.trim_end();
    let in_if = pre.contains("if (")
        && (term.ends_with("if (") || term.ends_with("&&") || term.ends_with("||"))
        && (post.starts_with(')') || post.starts_with("&&") || post.starts_with("||"));
    pre.trim_end().ends_with('!') || ternary || in_if
}

/// True when `body` tests `.<field>` somewhere before offset `upto`.
fn checked_before(body: &str, field: &str, upto: usize) -> bool {
    reads_of(body, field).into_iter().any(|r| r < upto && read_is_a_check(body, r, field))
}

/// The innermost named function (`function name(`, or a method `name: function (`) around offset `at`, as its offset
/// in `js` and its text from `function` to its closing brace.
fn enclosing_fn(js: &str, at: usize) -> (usize, &str) {
    for (p, _) in js[..at].rmatch_indices("function") {
        let named = js[p + "function".len()..].starts_with(' ') && js[p + "function ".len()..].starts_with(|c: char| c.is_ascii_alphabetic());
        let method = js[..p].trim_end().ends_with(':');
        if !(named || method) { continue; }
        let body = fn_body(&js[p..], "function");
        if p + body.len() > at { return (p, body); }
    }
    panic!("no named function holds offset {at}")
}

/// Re-homed, Details half (R2-1): a repaint never replaces an open task's Details. The panel
/// re-reads its own note on a new state, by the id it was opened with, and never opens another; the
/// panel registers as the `task` kind.
#[test]
fn a_note_drawer_is_never_hijacked_by_a_grades_repaint() {
    let js = details_js();
    assert!(js.contains("KnowluPanel.add(\"task\", {"), "Details registers the task panel");
    let on = fn_body(&js, "KnowluData.on(function (");
    assert!(on.contains("load(CUR.id)"), "a new state re-reads the open note by its own id: {on}");
    assert!(!on.contains("KnowluPanel.open(") && !on.contains("CUR.id = "), "a repaint never switches the open note");
    let load = fn_body(&js, "function load(");
    assert!(load.contains("KnowluData.call(\"note\", { id: id })"), "the note command");
    assert!(load.contains("CUR.id !== id"), "an answer for a note no longer open is dropped");
}

/// Re-homed: the body is saved with `set_body {id, expected, body}`, `expected` being the body the panel
/// last read; only a note in tasks/ or courses/ offers the editor ("Add notes" when empty).
#[test]
fn the_drawer_saves_a_body_with_expected() {
    let js = details_js();
    assert!(js.contains("var BODY_FOLDERS = { tasks: 1, courses: 1 };"), "the two body folders (commands.rs BODY_EDITABLE_FOLDERS)");
    let commands = read_app("src/commands.rs");
    assert!(commands.contains("pub const BODY_EDITABLE_FOLDERS: [&str; 2] = [\"tasks\", \"courses\"];"), "the host's list is still those two");
    let notes = fn_body(&js, "function notesHtml(");
    assert!(notes.contains("BODY_FOLDERS") && notes.contains("data-body-edit") && notes.contains("\"Add notes\""), "the editor's way in: {notes}");
    let save = fn_body(&js, "function saveBody(");
    assert!(save.contains("KnowluData.call(\"set_body\", { id: id, expected: ed.expected, body: ed.ta.value })"), "set_body with expected: {save}");
    let open = fn_body(&js, "function openBodyEditor(");
    assert!(open.contains("data-open-editor") && open.contains("ta.value = expected;"), "the editor opens on the body it read");
    for key in ["\"Enter\"", "ctrlKey", "\"Escape\""] {
        assert!(open.contains(key), "Ctrl+Enter saves, Escape cancels ({key})");
    }
}

/// Re-homed: no usage event carries body text, or any typed value; a body's events name the note's id
/// and the word "body" only.
#[test]
fn no_ui_event_carries_body_text() {
    let js = details_js();
    let lines = ev_lines(&js);
    assert!(lines.len() >= 6, "Details sends its edit events ({lines:?})");
    for line in &lines {
        for bad in [".value", ".body", "ta.", ".text", ".title", "before", "expected", "fields"] {
            assert!(!line.contains(bad), "a usage event carries {bad}: {line}");
        }
    }
    for kind in ["\"edit_started\"", "\"edit_committed\"", "\"edit_cancelled\""] {
        assert!(lines.iter().any(|l| l.contains(kind) && l.contains("\"body\"")), "the body sends {kind} as \"body\"");
    }
}

/// Re-homed: a poll (any newly painted state) never rebuilds an open editor, a field's or the body's.
#[test]
fn a_poll_leaves_an_open_editor_alone() {
    let js = details_js();
    let on = fn_body(&js, "KnowluData.on(function (");
    assert!(on.contains("if (!CUR || CUR.edit || CUR.bodyEd) { return; }"), "an open editor holds the panel as it is: {on}");
    let draw = fn_body(&js, "function draw(");
    assert!(draw.contains("if (CUR.edit || CUR.bodyEd) { return; }"), "draw() never replaces an open editor");
}

/// Re-homed: Saved · Undo for ten seconds. Undo's `expected` is the body of the re-read note (never the
/// textarea) and its body is the text before the edit.
#[test]
fn body_undo_sends_the_reread_body_as_expected() {
    let js = details_js();
    let undo = fn_body(&js, "function offerBodyUndo(");
    assert!(undo.contains("KnowluData.call(\"note\", { id: id })"), "the note is re-read first");
    assert!(undo.contains("KnowluData.call(\"set_body\", { id: id, expected: env.note.body || \"\", body: before })"), "Undo's expected is the re-read body: {undo}");
    assert!(undo.contains("10000"), "ten seconds");
    assert!(undo.contains("savedtoast") && undo.contains("\"Undo\""), "the Saved toast and its Undo");
    assert!(undo.contains("\"copy_text\""), "a refused Undo offers the previous text to copy");
    let save = fn_body(&js, "function saveBody(");
    assert!(save.contains("offerBodyUndo(id, before)") && save.contains("var before = ed.expected;"), "Undo offers the body as it was before the save");
}

/// Re-homed: the Saved toast belongs to the panel it was raised from. Opening another note or closing
/// the panel drops it, and a toast only rises for the note still open.
#[test]
fn the_saved_toast_dies_with_its_drawer() {
    let js = details_js();
    let drop = fn_body(&js, "function dropSaved(");
    assert!(drop.contains(".savedtoast"), "dropSaved removes every Saved toast");
    let render = fn_body(&js, "render: function (");
    assert!(render.contains("dropSaved();"), "opening a note drops the last one's toast");
    let close = fn_body(&js, "close: function (");
    assert!(close.contains("dropSaved();") && close.contains("CUR = null;"), "closing the panel drops it");
    let undo = fn_body(&js, "function offerBodyUndo(");
    assert!(undo.contains("if (!CUR || CUR.id !== id) { return; }"), "no toast for a note no longer open");
}

/// Re-homed: a conflict keeps the draft: the editor stays, its text is never refilled, the sentence
/// says so, and Copy and Reload (which asks before it drops a changed draft) are offered.
#[test]
fn a_body_conflict_keeps_the_draft() {
    let js = details_js();
    let save = fn_body(&js, "function saveBody(");
    assert!(save.contains("if (env && env.conflict) {") && save.contains("conflictState("), "a conflict (never read from the words) keeps the editor: {save}");
    let conflict = fn_body(&js, "function conflictState(");
    assert!(!conflict.contains("ta.value =") && !conflict.contains(".value = "), "the draft is never refilled");
    assert!(js.contains("This note changed since you opened it. Your text is still here. Copy it, then reload to see the new version."), "the shipped sentence");
    assert!(conflict.contains("data-body-copy") && conflict.contains("data-body-reload"), "Copy and Reload");
    assert!(conflict.contains("KnowluData.call(\"copy_text\", { text: ed.ta.value })"), "Copy copies the draft");
    assert!(conflict.contains("window.confirm("), "Reload asks before it drops a changed draft");
}

/// Re-homed parts of `the_page_says_it_once_and_says_it_honestly` (plan §7): a one-sided range names the
/// bound that exists (never "from 0 to null"), and a progress of 100 closes the task in the same write.
#[test]
fn details_bounds_are_one_sided_and_progress_100_is_done() {
    let js = details_js();
    assert!(js.contains("var NUMERIC_RANGE = { importance: [1, 5, 1], progress: [0, 100, 5], effort_hours: [0, null, 0.5], slice_hours: [0, null, 0.5], rank_override: [null, null, null] };"), "the ranges");
    let bound = fn_body(&js, "function boundWords(");
    assert!(bound.contains("\" from \"") && bound.contains("\" at least \"") && bound.contains("\" at most \""), "each bound in its own words: {bound}");
    assert!(js.contains("function progressFields(pct) { var f = { progress: pct }; if (pct === 100) { f.status = \"done\"; } return f; }"), "progressFields");
    let finish = fn_body(&js, "function finishEdit(");
    assert!(finish.contains("progressFields(num)"), "a typed progress commits through progressFields");
    assert!(finish.contains("if (v === \"\") {"), "an emptied number is a cancel, never a null write");
}

/// A4: Start by, slack and "Won't fit" (with its reason) appear in Details, from the engine's row, and
/// nowhere else (Home and Tasks never show them). The row's `why` and a pending change's sentence too.
#[test]
fn details_shows_start_by_slack_and_wont_fit() {
    let js = details_js();
    let top = fn_body(&js, "function topHtml(");
    for (read, label) in [("row.start_by", "\"Start by\""), ("row.slack_days", "\"Slack\""), ("row.fit_text", "\"Won't fit\"")] {
        assert!(top.contains(read) && top.contains(label), "Details shows {label} from {read}: {top}");
    }
    assert!(top.contains("h(row.fit_why)"), "and the reason it won't fit");
    assert!(top.contains("h(row.why)"), "the row's why");
    assert!(top.contains("row.amend_badge"), "a pending change's sentence");
    for (f, text) in scripts() {
        if f == "js/carried/details.js" { continue; }
        let code = strip_comments(&text);
        for no in [".start_by", ".slack_days", ".fit_text", ".fit_why"] {
            assert!(!code.contains(no), "{f} shows {no}; it lives in Details only (A4)");
        }
    }
}

/// Note §5: Details edits the fourteen fields the host accepts (`EDITABLE`, app/src/commands.rs), and no
/// other; `kind` and `level` only on a commitment note; id, source_uid, also_uids and judgment are shown
/// read-only; click to edit, Enter or blur commits, Escape cancels (and keeps the panel open), each with
/// its event; a field write is `set_fields`; delete is `delete_note` behind confirm(); the flag is
/// `open_issue` with eight categories and free text.
#[test]
fn details_edits_the_fourteen_fields() {
    let js = details_js();
    let ours = list_after(&js, "var EDITABLE");
    let host = list_after(&read_app("src/commands.rs"), "pub const EDITABLE");
    assert_eq!(host.len(), 14, "the host accepts fourteen fields");
    assert_eq!(ours, host, "Details lists exactly the host's EDITABLE, in its order");
    assert_eq!(list_after(&js, "var COMMITMENT_ONLY"), ["kind", "level"], "kind and level are a commitment's");
    assert!(js.contains("n.folder === \"commitments\""), "and are shown only on a commitment note");
    assert_eq!(list_after(&js, "var READ_ONLY"), ["id", "source_uid", "also_uids", "judgment"], "the four read-only fields");
    let ro = fn_body(&js, "function roRowHtml(");
    assert!(!ro.contains("data-field"), "a read-only field takes no edit");
    let start = fn_body(&js, "function startEdit(");
    assert!(start.contains("ev(\"edit_started\", CUR.id, field);"), "edit_started");
    for key in ["\"Enter\"", "\"Escape\"", "\"blur\"", "stopPropagation()"] {
        assert!(start.contains(key), "click to edit: {key}");
    }
    let finish = fn_body(&js, "function finishEdit(");
    assert!(finish.contains("ev(\"edit_cancelled\", id, field);"), "edit_cancelled");
    let commit = fn_body(&js, "function commitEdit(");
    assert!(commit.contains("KnowluData.call(\"set_fields\", { id: id, fields: fields })"), "a field write is set_fields: {commit}");
    assert!(commit.contains("if (env && env.ok) {") && commit.contains("ev(\"edit_committed\", id, field);"), "edit_committed only on success");
    let del = fn_body(&js, "function archive(");
    let ask = del.find("window.confirm(").expect("delete asks first");
    assert!(ask < del.find("KnowluData.call(\"delete_note\", { id: id })").expect("delete_note"), "confirm() comes before delete_note");
    for cat in ["wrong-effort", "wrong-course", "duplicate", "should-not-exist", "wrong-tier", "wrong-date", "wrong-verdict", "other"] {
        assert!(js.contains(&format!("\"{cat}\"")), "the flag offers {cat}");
    }
    let flag = fn_body(&js, "function sendFlag(");
    assert!(flag.contains("KnowluData.call(\"open_issue\", { target: id, categories: cats, text: ta.value })"), "the flag is open_issue: {flag}");
    assert!(flag.contains("ev(\"issue_opened\", id, kind);"), "issue_opened");
    assert!(js.contains("<textarea"), "free text beside the categories");
    assert!(!js.contains("class=\"chip") && !js.contains("chips"), "toggles, never chips");
}

/// v0.4.7, spec D10 (plan T1a; Quinn, 2026-12-02: "Details and Lock in only"): an **Open** button, `data-dt-open`, in
/// the actions row, drawn only behind the note's `link`, which the read model sets only for a link that would open
/// (D9). The check is on the button's own line, before it (`n.link ? '<button … data-dt-open>Open</button>' : ""`), so
/// an earlier check of the link elsewhere in the function does not count. The page reads the read model's `link`,
/// never `frontmatter.link`. Red until T8.
#[test]
fn details_draws_open_only_behind_the_notes_link() {
    let js = details_js();
    let acts = fn_body(&js, "function actsHtml(");
    let at = acts.find("data-dt-open").expect("the actions row draws Open, data-dt-open");
    let start = acts[..at].rfind('\n').map_or(0, |i| i + 1);
    let line = &acts[start..at + acts[at..].find('\n').unwrap_or(acts.len() - at)];
    assert!(line.contains("<button") && line.contains(">Open<"), "Open is a button: {line}");
    assert!(checked_before(line, "link", at - start), "Open is drawn only behind the note's link, on its own line: {line}");
    let draws = js.lines().filter(|l| l.contains("data-dt-open") && l.contains("<button")).count();
    assert_eq!(draws, 1, "Details draws Open in one place");
    for no in ["frontmatter.link", "fm.link", "\"link\"", "'link'"] {
        assert!(!js.contains(no), "Details reads {no}; Open goes by the read model's note.link (spec D9)");
    }
}

/// D10: when the note's link would not open, the read model's `link_refused` sentence shows in its place: drawn only
/// behind `link_refused`, escaped as the page escapes text, and read nowhere else. Red until T8.
#[test]
fn details_shows_the_refused_line_only_behind_link_refused() {
    let js = details_js();
    let reads = reads_of(&js, "link_refused");
    assert!(!reads.is_empty(), "Details reads the note's link_refused");
    let mut shown = 0;
    for at in reads {
        let pre = before_read(&js, at);
        if pre.ends_with("h(") {
            shown += 1;
            let (start, body) = enclosing_fn(&js, at);
            assert!(checked_before(body, "link_refused", at - start), "the refused line is drawn only behind link_refused: {body}");
        } else {
            let line = js[..at].lines().last().unwrap_or("");
            assert!(read_is_a_check(&js, at, "link_refused"), "link_refused is drawn through h() or tested, nothing else: {line}");
        }
    }
    assert!(shown >= 1, "the refused sentence is drawn, through h()");
}

/// D8, D10: Open sends `open_task_link` with the open note's id (never its address), from the click on
/// `data-dt-open`; an `{ok: false}` answer shows its sentence in place in the panel, escaped, not as a toast. Opening
/// a page records nothing (plan §10): no usage event.
#[test]
fn details_open_sends_the_notes_id_and_shows_a_refusal_in_place() {
    let js = details_js();
    let call = js.find("KnowluData.call(\"open_task_link\", ").expect("Details sends open_task_link");
    let (start, opener) = enclosing_fn(&js, call);
    let arg = fn_body(&js[call..], "{");
    assert!(arg == "{ id: CUR.id }" || (arg == "{ id: id }" && opener.contains("var id = CUR.id;")), "open_task_link names the open note's id: {arg}");
    let name = opener["function ".len()..].split('(').next().unwrap_or("").trim();
    let bind = fn_body(&js, "function bindBody(");
    let click = bind.lines().find(|l| l.contains("closest(\"[data-dt-open]\")")).expect("a click on Open is bound");
    assert!(start == js.find("function bindBody(").unwrap() || click.contains(&format!("{name}(")), "the click on Open calls {name}: {click}");
    let answer = &opener[call - start..];
    assert!(answer.contains("env.ok"), "the answer's ok decides what shows: {opener}");
    let said: Vec<&str> = answer.lines().filter(|l| l.contains("KnowluKit.refusal(env)")).collect();
    assert!(!said.is_empty(), "an {{ok: false}} answer shows its sentence: {opener}");
    for line in said {
        assert!(line.contains("h(KnowluKit.refusal(env))") || line.contains(".textContent = "), "its sentence shows in place, escaped: {line}");
    }
    assert!(!opener.contains("KnowluKit.toast("), "the refusal shows in place, not as a toast: {opener}");
    assert!(!opener.lines().any(is_ev_call), "opening a page records nothing: {opener}");
}
