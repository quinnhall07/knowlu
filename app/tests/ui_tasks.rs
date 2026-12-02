//! T10, Tasks (v0.4.0 note §4 "Tasks", plan §5 T10): pins on `js/pages/tasks.js` and `css/tasks.css`.
//! Red first: against T5's placeholders every test here fails. The re-homed test keeps its old name
//! and behaviour (plan §7) and reads the new file.

#[path = "support/ui_common.rs"]
mod ui_common;

use ui_common::*;

fn tasks_js() -> String { strip_comments(&read("js/pages/tasks.js")) }
fn tasks_css() -> String { strip_css_comments(&read("css/tasks.css")) }

/// The one line of `js` that starts (after its indent) with `head`.
fn line_starting<'a>(js: &'a str, head: &str) -> &'a str {
    js.lines().map(str::trim).find(|l| l.starts_with(head)).unwrap_or_else(|| panic!("tasks.js has no line starting {head:?}"))
}

/// Pin 7 (ruling 7): the default view has no Priority column, and its order is the engine's. The
/// columns are check, Task, Class, Due, Estimate; Sort offers priority (the default, the rows exactly
/// as `S.list.rows` gives them), due date, name, class and estimate, and nothing else: no row carries a
/// type (note §1 cuts the Type column to v0.5.0), so no Type column or sort is offered.
#[test]
fn tasks_default_view_has_no_priority_column_and_state_order() {
    let js = tasks_js();
    assert!(js.contains("KnowluRouter.add(\"tasks\""), "Tasks registers its route");
    let head = line_starting(&js, "var HEAD_HTML = ");
    for col in [">Task<", ">Class<", ">Due<", ">Estimate<"] {
        assert!(head.contains(col), "the column head names {col}: {head}");
    }
    for no in ["Priority", "Type", "Importance", "Rank"] {
        assert!(!head.contains(no), "no {no} column: {head}");
    }
    let sort = line_starting(&js, "var SORT_HTML = ");
    let values: Vec<&str> = sort.split("<option value=\"").skip(1).map(|s| s.split('"').next().unwrap()).collect();
    assert_eq!(values, ["rank", "due", "name", "class", "estimate"], "the five sorts, priority first");
    assert!(!sort.contains("type") && !sort.contains("Type"), "no Type sort: no row carries a type");
    assert!(js.contains("var SORT = \"rank\";"), "priority is the default sort");
    let sorted = fn_body(&js, "function sorted(");
    assert!(sorted.contains("if (SORT === \"rank\") { return rows.slice(); }"), "priority keeps the engine's order unchanged: {sorted}");
    assert!(js.contains("st.list.rows"), "the rows are S.list.rows (the all view)");
    for no in ["importance", "rank_override", "urgency"] {
        assert!(!sorted.contains(no) && !fn_body(&js, "function cmp(").contains(no), "the page never ranks by {no} itself");
    }
}

/// Note §4: Open is grouped Late / Today / This week / Later / No date by the row's `due`, read
/// through the one date rule (`KnowluFmt.parse`, "now" from `KnowluFmt.now()`, which is `S.now`).
#[test]
fn tasks_groups_by_due() {
    let js = tasks_js();
    assert!(js.contains("var GROUPS = [\"Late\", \"Today\", \"This week\", \"Later\", \"No date\"];"), "the five groups, in order");
    let group = fn_body(&js, "function groupOf(");
    assert!(group.contains("KnowluFmt.parse(r.due)") && group.contains("KnowluFmt.now()"), "grouped by due against S.now: {group}");
    assert!(!js.contains("due_short") && !js.contains("new Date()") && !js.contains("Date.now()"), "no second clock or date text of the page's own");
    let open = fn_body(&js, "function openHtml(");
    assert!(open.contains("GROUPS.forEach(") && open.contains("groupOf(r) === g"), "each group lists its rows, in the sorted order");
    let due = fn_body(&js, "function dueHtml(");
    assert!(due.contains("KnowluFmt.due(r.due)"), "a due is said by the one date rule");
    assert!(due.contains("tk-late") && due.contains(">Late<"), "late is said in words, not colour alone");
    assert!(tasks_css().contains(".tk-late") && tasks_css().contains("var(--error)"), "and in the error colour");
}

/// I1 (re-homed F7 line, Tasks half): `S.list.unreadable` is a line above the list, with each path,
/// never hidden.
#[test]
fn tasks_renders_list_unreadable() {
    let js = tasks_js();
    assert!(js.contains("st.list.unreadable"), "Tasks reads S.list.unreadable");
    let line = fn_body(&js, "function unreadHtml(");
    assert!(line.contains("\"1 task note can't be read\"") && line.contains("\" task notes can't be read\""), "the count, singular at one: {line}");
    assert!(line.contains("paths.map(pathHtml).join(\"\")"), "every path is listed");
    let path = fn_body(&js, "function pathHtml(");
    assert!(path.contains("h(p)"), "a path goes through h()");
    let draw = fn_body(&js, "function draw(");
    assert!(draw.contains("UNREAD.hidden = !bad.length;"), "the line shows whenever a note is unreadable, whatever the tab or filter");
}

/// Re-homed (plan §7): Done lists `S.closed_this_week`, and Undo is offered only on a row whose `undo`
/// the engine set. Undo is the student's own `set_fields {status: "active"}`, its button held while
/// the write is out and given back on a refusal.
#[test]
fn closed_this_week_offers_undo_only_where_the_engine_says_so() {
    let js = tasks_js();
    assert!(js.contains("st.closed_this_week"), "Done reads S.closed_this_week");
    let row = fn_body(&js, "function closedHtml(");
    assert!(row.contains("data-undo-close=\""), "the Undo control");
    assert!(row.contains("k.undo && k.id ?"), "Undo only where the engine says undo (and the row has an id): {row}");
    assert!(row.contains("h(k.title)"), "the title through h()");
    assert!(!row.contains("ev("), "a closed row sends no event of its own");
    let undo = fn_body(&js, "function undoClose(");
    assert!(undo.contains("KnowluData.call(\"set_fields\", { id: id, fields: { status: \"active\" } })"), "Undo is set_fields status active: {undo}");
    assert!(undo.contains("btn.disabled = true;") && undo.contains("btn.disabled = false;"), "held while pending, given back on a refusal");
    assert!(undo.contains("KnowluKit.refusal(env)"), "a refusal is said");
    assert!(js.contains("closest(\"[data-undo-close]\")"), "the button is bound");
}

/// S-02/H-13 (v0.4.2): Done lists `S.closed_this_week` as the engine sends it. The engine alone
/// decides what is a closed task (approval cards, commitments and re-opened tasks are its to leave
/// out), so the page never filters a close by its path or kind, and never re-orders the list: the
/// rows keep the order of each note's latest close, whatever the sort.
#[test]
fn done_lists_the_closed_list_as_it_comes() {
    let js = tasks_js();
    let draw = fn_body(&js, "function draw(");
    assert!(draw.contains("var closedAll = Array.isArray(st.closed_this_week) ? st.closed_this_week : [];"), "Done reads S.closed_this_week: {draw}");
    assert!(draw.contains("closedAll.filter(keepClosed)"), "only the page's own filters apply to a close: {draw}");
    assert!(!draw.contains("sorted(closed") && !draw.contains("closed.sort(") && !draw.contains("closedAll.sort("), "the closes keep the engine's order: {draw}");
    let keep = fn_body(&js, "function keepClosed(");
    let row = fn_body(&js, "function closedHtml(");
    for (f, body) in [("keepClosed", &keep), ("closedHtml", &row)] {
        for no in ["k.path", "approvals/", "commitments/", "k.kind", "k.type", "status"] {
            assert!(!body.contains(no), "{f} second-guesses the engine's closed list ({no}): {body}");
        }
    }
}

/// F-19/H-13 (v0.4.2): a closed row carries its class. Done draws it in the Class column as an open
/// row does (`classHtml`, the class's mark, code and link), its done mark fills with the class colour
/// (A8; ink with no course entry), and who closed it ("You", "Knowlu", "Lapsed") is said beside when.
/// The class filter now applies to a close (matched the engine's way, `slugOf`), and search reads its
/// class's words; a due filter still leaves a close out, since a close carries no due.
#[test]
fn a_closed_row_carries_its_class() {
    let js = tasks_js();
    let row = fn_body(&js, "function closedHtml(");
    assert!(row.contains("classHtml(k)"), "the Class column is the row's class, drawn as an open row's: {row}");
    assert!(row.contains("KnowluKit.doneMarkHtml(k.course)"), "the kit's done mark, in the row's class: {row}");
    assert!(row.contains("h(k.title)") && row.contains("KnowluFmt.done(k.when)"), "the title through h(), when by the one date rule: {row}");
    assert!(row.contains("tk-who") && row.contains("WHO[k.mark]"), "who closed it is still said: {row}");
    let kit = strip_comments(&read("js/kit.js"));
    let mark = fn_body(&kit, "function doneMarkHtml(");
    assert!(mark.contains("KnowluCourses.slot(KnowluCourses.match(course))"), "the class's slot, matched the engine's way: {mark}");
    assert!(mark.contains("ck ck-done no-preview") && mark.contains("<span") && !mark.contains("<button") && !mark.contains("data-ck"), "a picture, never a control: {mark}");
    assert!(kit.contains("doneMarkHtml: doneMarkHtml,"), "the kit exports it");
    let keep = fn_body(&js, "function keepClosed(");
    assert!(keep.contains("if (CLS && slugOf(k) !== CLS) { return false; }"), "the class filter applies to a close: {keep}");
    assert!(keep.contains("if (DUE) { return false; }"), "a close carries no due, so a due filter leaves it out: {keep}");
    assert!(keep.contains("classWords(k)"), "search reads the close's class words: {keep}");
    assert!(!tasks_css().contains("a close names no class"), "tasks.css still says a close names no class");
}

/// v0.4.3 F-20 (note D5, T14): "Show earlier" sits at the foot of Done, and Done only (review M1: on All, under open
/// rows, it would read as earlier open tasks), outside the list, so it shows on an empty week too. It asks `closed_tasks` (120 days, `State`'s row shape) only when the
/// student presses it, never on the poll: data.js never names it. Once loaded, Done lists that answer as it comes (the
/// week is its tail), with Undo where the engine set it; a change to the week's closes, or an Undo, asks again, so the
/// term never goes stale, and an Undo whose week change already asked again does not ask a second time (review M2). With nothing older than the week the foot says so. Leaving Tasks forgets the term.
#[test]
fn show_earlier_loads_the_term_on_request_and_undo_works_on_it() {
    let js = tasks_js();
    assert!(js.contains("var EARLIER_HTML = '<button class=\"tbtn\" type=\"button\" data-tk-earlier>Show earlier</button>';"), "the control");
    assert!(js.contains("var NONE_EARLIER_HTML = '<p class=\"tk-foot-h\">Nothing closed earlier.</p>';"), "the foot when nothing is older");
    let page = &js[js.find("var PAGE_HTML = ").expect("PAGE_HTML")..js.find("var TAB = ").expect("TAB")];
    let foot = page.find("<div class=\"tk-foot\" data-tk-foot hidden></div>").expect("the foot is in the page");
    assert!(foot > page.find("data-tk-empty").expect("the empty line"), "the foot comes after the list and its empty line: {page}");

    assert_eq!(js.matches("KnowluData.call(\"closed_tasks\", {})").count(), 1, "one read of closed_tasks");
    let load = fn_body(&js, "function loadEarlier(");
    assert!(load.contains("KnowluData.call(\"closed_tasks\", {})"), "loadEarlier asks closed_tasks: {load}");
    assert!(load.contains("EARLIER = env.closed;"), "the answer's rows, as they come: {load}");
    assert!(load.contains("EARLIER_WEEK = week;") && load.contains("seq !== EARLIER_SEQ"), "read against the week it was asked for; a late answer is dropped: {load}");
    assert!(load.contains("btn.disabled = true;") && load.contains("btn.disabled = false;") && load.contains("KnowluKit.refusal(env)"), "held while out, given back and said on a refusal: {load}");
    assert!(js.contains("var more = t.closest(\"[data-tk-earlier]\");") && js.contains("loadEarlier(more, weekKey(KnowluData.state()));"), "the press asks");
    assert!(commands_sent(&read("js/pages/tasks.js")).contains(&"closed_tasks".to_string()), "Tasks sends closed_tasks");
    assert!(console_commands().contains(&"closed_tasks".to_string()), "the console registers it");
    assert!(!read("js/data.js").contains("closed_tasks"), "never on the poll: data.js never asks for the term");
    assert!(js.contains("update: function (st) { draw(st); },"), "the route's update only draws");

    let draw = fn_body(&js, "function draw(");
    let term = draw.find("if (EARLIER) {").expect("draw reads the term only once asked");
    assert!(draw[term..].starts_with("if (EARLIER) {\n      if (weekKey(st) !== EARLIER_WEEK) { loadEarlier(null, weekKey(st)); }\n      closedAll = EARLIER;"), "a changed week asks again; Done lists the term: {draw}");
    assert!(!draw.contains("EARLIER.sort(") && !draw.contains("sorted(EARLIER"), "the term keeps the engine's order: {draw}");
    assert!(draw.contains("FOOT.hidden = !footHtml;") && draw.contains("FOOT.innerHTML = footHtml;"), "the foot hides when it has nothing to say: {draw}");
    assert!(draw.contains("var footHtml = TAB !== \"done\" ? \"\" : !EARLIER ? EARLIER_HTML : EARLIER.length <= week.length ? NONE_EARLIER_HTML : \"\";"), "Done only; the button until asked, then a line only when nothing is older: {draw}");
    let undo = fn_body(&js, "function undoClose(");
    assert!(undo.contains("var asked = EARLIER_SEQ;"), "the ask in hand before the write: {undo}");
    assert!(undo.find("var asked = EARLIER_SEQ;") < undo.find("KnowluData.call(\"set_fields\""), "recorded before set_fields is sent: {undo}");
    assert!(undo.contains("if (EARLIER && EARLIER_SEQ === asked) { loadEarlier(null, weekKey(KnowluData.state())); }"), "an Undo on an older close asks again, once; one draw() already re-asked for does not: {undo}");
    let row = fn_body(&js, "function closedHtml(");
    assert!(row.contains("k.undo && k.id ?"), "an older close offers Undo where the engine set it: {row}");
    let unmount = &js[js.find("unmount: function (").expect("unmount")..];
    assert!(unmount.contains("EARLIER = null;") && unmount.contains("EARLIER_SEQ += 1;"), "leaving Tasks forgets the term and drops an answer in flight");
    let css = tasks_css();
    assert!(css.contains(".tk-foot[hidden] { display: none; }"), "the foot hides");
}

/// Note §4: New task is `create_task {fields: {title, course, due, effort_hours}}`; data.js adds the
/// view and adopts the answer, so the page passes neither.
#[test]
fn new_task_calls_create_task() {
    let js = tasks_js();
    let submit = fn_body(&js, "function submitNew(");
    assert!(submit.contains("KnowluData.call(\"create_task\", { fields: fields })"), "create_task with the fields: {submit}");
    for f in ["title: title", "course: ", "due: ", "effort_hours: "] {
        assert!(submit.contains(f), "the form sends {f}");
    }
    assert!(!submit.contains("view:"), "the view is data.js's to add");
    assert!(submit.contains("KnowluKit.refusal(env)"), "a refusal is said");
    let page = line_starting(&js, "var FORM_HTML = ");
    for name in ["name=\"title\"", "name=\"course\"", "name=\"due\"", "name=\"effort_hours\""] {
        assert!(page.contains(name), "the form has {name}");
    }
    assert!(js.contains("data-tk-new"), "the New task control");
}

/// Re-homed, Tasks half (plan §7): the page renders the engine's empty strings, never its own copy of
/// them: `S.list.empty_text` for Open, `S.texts.closed` for Done.
#[test]
fn the_page_renders_the_engines_empty_strings_not_its_own() {
    let js = tasks_js();
    for own in ["Nothing active", "Nothing is at risk", "Queue clear", "Nothing closed this week.", "No open issues", "Nothing to know right now."] {
        assert!(!js.contains(own), "tasks.js hardcodes {own:?}; it renders the engine's empty_text");
    }
    assert!(js.contains("st.list.empty_text"), "Open's empty line is S.list.empty_text");
    assert!(js.contains("st.texts.closed"), "Done's empty line is S.texts.closed");
}

/// A8 and plan §3: a row's check is the one kit control (`KnowluKit.checkHtml`), which fills with the
/// row's class colour; Tasks never repaints it ink or gray. A name opens Details (`data-det`, the
/// `task` panel), and the list holds a reorder while the pointer is over it (`data-rows`).
#[test]
fn tasks_rows_use_the_one_check_and_open_details() {
    let js = tasks_js();
    let row = fn_body(&js, "function rowHtml(");
    assert!(row.contains("KnowluKit.checkHtml(r)"), "the one check control");
    assert!(row.contains("data-det=\"") && row.contains("data-id=\"") && row.contains("data-kind=\"task\""), "a row opens Details and is observed as a task");
    assert!(row.contains("h(r.title)"), "the name through h()");
    assert!(!js.contains("set_fields\", { id: r.id") && !js.contains("progress: 100"), "Tasks writes no check of its own");
    assert!(js.contains("KnowluPanel.open(\"task\", "), "a name opens the Details panel");
    assert!(js.contains("data-rows"), "the list holds a reorder under the pointer");
    let css = tasks_css();
    for (i, _) in css.match_indices(".ck") {
        let rule = &css[i..i + css[i..].find('}').unwrap_or(css.len() - i)];
        for gray in ["--ink-3", "--ink-2", "--cc:", "--cc-edge:", "gray", "grey"] {
            assert!(!rule.contains(gray), "tasks.css repaints the check ({gray}): {rule}");
        }
    }
}

/// Note §4 and §8 (Waiting's "Needs a date" link): the class, due and search filters are page-local;
/// the due filter can be named by the route (`#tasks/none`), read as `ctx.arg`, never the address's
/// query.
#[test]
fn tasks_filters_are_page_local_and_the_route_names_the_due_filter() {
    let js = tasks_js();
    let due = line_starting(&js, "var DUE_HTML = ");
    let values: Vec<&str> = due.split("<option value=\"").skip(1).map(|s| s.split('"').next().unwrap()).collect();
    assert_eq!(values, ["", "late", "today", "week", "none"], "any, Late, Today, This week, No date");
    assert!(js.contains("ctx.arg"), "the route's argument names a due filter");
    // Wave-A review M2: a due link filters that visit only; Tasks opened without one shows every due date.
    let mount = fn_body(&js, "mount: function (");
    assert!(mount.contains("DUE = ctx && DUE_ARGS.indexOf(ctx.arg) >= 0 ? ctx.arg : \"\";"), "mount resets the due filter: {mount}");
    let keep = fn_body(&js, "function keep(");
    for f in ["CLS", "DUE", "Q"] {
        assert!(keep.contains(f), "the {f} filter applies");
    }
    for no in ["localStorage", "location.search", "URLSearchParams", "location.hash ="] {
        assert!(!js.contains(no), "the filters stay on the page: {no}");
    }
}
