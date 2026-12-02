//! T9, Lock in (v0.4.0 note §4 "Lock in", plan §5 T9, §6): pins on `js/pages/lockin.js` and
//! `css/lockin.css`. Red first: against T5's placeholders every test here fails. v0.4.7's pins on Open (spec
//! `2026-12-02-open-on-a-task-design.md` D11, plan T1a), and the router's `entry` they rest on, are red until that
//! release's T8.

#[path = "support/ui_common.rs"]
mod ui_common;

use ui_common::*;

fn lockin_js() -> String { strip_comments(&read("js/pages/lockin.js")) }
fn lockin_css() -> String { strip_css_comments(&read("css/lockin.css")) }

/// Note §4: the queue is Home's order (Do today's rows, then Recommended's) from the chosen id
/// (`#lockin/<id>`, the router's argument), open rows only; the page never ranks, and stores
/// nothing: no storage, no setting, no command of its own (the one check is the kit's) but v0.4.7's
/// `open_task_link`, which opens the task's page and writes nothing (spec D8, D11).
#[test]
fn lockin_queue_is_homes_order_and_stores_nothing() {
    let js = lockin_js();
    assert!(js.contains("KnowluRouter.add(\"lockin\""), "Lock in registers its route");
    let order = fn_body(&js, "function homeOrder(");
    let md = order.find("st.must_do").expect("Do today's rows");
    let rec = order.find("st.recommended").expect("then Recommended's");
    assert!(md < rec, "Do today first, then Recommended: {order}");
    assert!(order.contains("x.row"), "a Recommended entry's row: {order}");
    let from = fn_body(&js, "function queueFrom(");
    assert!(from.contains("homeOrder(st)") && from.contains("r.status !== \"done\""), "open rows in Home's order: {from}");
    assert!(from.contains(".slice(at)"), "from the chosen id: {from}");
    assert!(from.contains("return at < 0 ? open : open.slice(at);"), "an unknown id starts at the lead: {from}");
    let mount = fn_body(&js, "mount: function (");
    assert!(mount.contains("queueFrom(ctx.state, ctx.arg || \"\")"), "the chosen id is the route's argument: {mount}");
    assert!(!js.contains(".sort("), "the page never ranks");
    for no in ["localStorage", "sessionStorage", "indexedDB", "set_settings", "set_fields", "create_task"] {
        assert!(!js.contains(no), "Lock in stores something ({no})");
    }
    let sent = commands_sent(&js);
    assert!(sent.iter().all(|c| c == "open_task_link"), "Lock in sends no command of its own but open_task_link: {sent:?}");
}

/// Note §4: Done is the check (`KnowluKit.check`: `set_fields {progress: 100, status: "done"}`), quiet, and
/// the beat's Undo is its Undo (`KnowluKit.uncheck`). The ring on the field is the page's own button,
/// not the kit's `data-ck`, so one press writes once. Then the beat: what is left, the finished one,
/// the next one, Start next; with nothing left, the closing page and Home. End leaves for Home.
#[test]
fn lockin_done_is_check() {
    let js = lockin_js();
    let done = fn_body(&js, "function finish(");
    assert!(done.contains("KnowluKit.check(cur, { quiet: true })"), "Done is the kit's check, quiet: the beat is its Undo, so no Done toast (T05): {done}");
    assert!(done.contains("if (!env || !env.ok)"), "a refused check stays on the assignment: {done}");
    let undo = fn_body(&js, "function undo(");
    assert!(undo.contains("KnowluKit.uncheck("), "the beat's Undo is the kit's uncheck: {undo}");
    assert!(!js.contains("data-ck") && !js.contains("progress:") && !js.contains("\"progress\""), "no second check control, no write of its own");
    assert!(js.contains("closest(\"[data-lk-done]\")"), "Done and the ring are bound");
    for (hook, words) in [("data-lk-next", ">Start next<"), ("data-lk-break", ">Break now<"), ("data-lk-skip", ">Skip break<"), ("data-lk-hide", "Hide time")] {
        assert!(js.contains(hook) && js.contains(words), "the {words} control ({hook})");
    }
    assert!(js.contains("href=\"#home\"") && js.contains(">End<") && js.contains(">Home<"), "End and the closing page's Home go to #home");
    // the clocks, the break and the beat are the page's own and store nothing (note §4)
    assert!(js.contains("var FOCUS_MS = 25 * 60000;") && js.contains("var BREAK_MS = 5 * 60000;"), "a 25-minute stretch and a 5-minute break");
    // review M2: after each step the new primary control takes the focus
    for (f, want) in [
        ("function finish(", "focusOn(MODE === \"beat\" ? \"[data-lk-next]\" : \".lk-home\")"),
        ("function undo(", "focusOn(\".lk-acts [data-lk-done]\")"),
        ("function next(", "focusOn(\".lk-acts [data-lk-done]\")"),
        ("function takeBreak(", "focusOn(\"[data-lk-skip]\")"),
        ("function skipBreak(", "focusOn(\"[data-lk-hide]\")"),
    ] {
        assert!(fn_body(&js, f).contains(want), "{f} moves the focus ({want})");
    }
    let unmount = fn_body(&js, "unmount: function (");
    assert!(unmount.contains("clearInterval(TIMER)"), "the clock stops with the page: {unmount}");
}

/// S-03 (v0.4.2, H-14): after Start next the address names the assignment now shown, so a reload or a copied address
/// opens on it, not on the one just finished. It is replaced in place through the router (`KnowluRouter.replace`,
/// `history.replaceState`): a hash change would reach the router's hashchange and remount the page, losing the queue,
/// the clock and the beat's Undo. Going through the router keeps its argument on the assignment shown (review M2), so a
/// later `go()` to it remounts nothing; the router's half is `ui_shell::the_router_replaces_the_address_and_keeps_its_argument`.
#[test]
fn start_next_puts_the_shown_assignment_in_the_address() {
    let js = lockin_js();
    let next = fn_body(&js, "function next(");
    let mode = next.find("MODE = \"focus\"").expect("Start next moves to the next assignment");
    let addr = next.find("KnowluRouter.replace(\"lockin/\" + encodeURIComponent(QUEUE[POS].id));").expect("the address names the assignment now shown, through the router");
    assert!(mode < addr, "the address follows the move: {next}");
    assert!(!js.contains("location.hash =") && !js.contains("location.hash="), "Lock in never sets location.hash: a hash change remounts the page");
    assert!(!js.contains("history."), "Lock in never writes the address behind the router's back, and never pushes: Back leaves Lock in");
}

/// DESIGN.md "Lock in", A8, D6: the page hides the sidebar on its own route and scales by one unit
/// held between .7 and 1.25; a finished assignment's mark fills with its class colour, never gray;
/// the soft field and the filled controls come from the slot table (`--soft`, `--do-bg`, `--nx-bg`).
#[test]
fn lockin_scales_hides_the_sidebar_and_fills_done_with_the_class_colour() {
    let css = lockin_css();
    assert!(css.contains("html[data-route=\"lockin\"] .side"), "the sidebar steps aside on Lock in");
    assert!(css.contains("clamp(.7px,") && css.contains("1.25px)"), "one unit, .7 to 1.25");
    for v in ["var(--soft)", "var(--do-bg", "var(--nx-bg"] {
        assert!(css.contains(v), "the slot table's {v}");
    }
    assert!(!css.contains("color-mix(in oklab, var(--cc)"), "no soft mix written by hand");
    let mut rules = 0usize;
    for (i, _) in css.match_indices(".lk-on") {
        let rule = &css[i..i + css[i..].find('}').unwrap_or(css.len() - i)];
        rules += 1;
        for gray in ["--ink-3", "--ink-2", "--line", "gray", "grey", "--shade-"] {
            assert!(!rule.contains(gray), "a finished mark is gray ({gray}): {rule}");
        }
    }
    assert!(rules >= 1, "the finished mark has its rule");
    // review M3: every page's CSS shares one document, so a rule on span.ck is Lock in's own
    assert!(css.contains(".lk-stage span.ck"), "the passive mark's rule is scoped");
    for (i, _) in css.match_indices("span.ck") {
        assert!(css[..i].ends_with(".lk-stage "), "an unscoped span.ck rule would reach other pages' marks");
    }
    for (i, _) in css.match_indices(".ck") {
        let rule = &css[i..i + css[i..].find('}').unwrap_or(css.len() - i)];
        for gray in ["--ink-3", "gray", "grey"] {
            assert!(!rule.contains(gray), "lockin.css repaints a check gray ({gray}): {rule}");
        }
    }
}

// ---- a task's page (v0.4.7, spec D11, plan T1a) --------------------------------------------------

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

/// True when `body` tests `.<field>` before offset `upto`: `!x.f`, `x.f ? … : …`, or a whole term of an `if (…)`
/// condition (one that starts right after `if (`, `&&` or `||`; `if (f(x.f))` passes the value on).
fn checked_before(body: &str, field: &str, upto: usize) -> bool {
    reads_of(body, field).into_iter().filter(|&r| r < upto).any(|at| {
        let line_start = body[..at].rfind('\n').map_or(0, |i| i + 1);
        let pre = body[line_start..at].trim_end_matches(|c: char| c.is_ascii_alphanumeric() || "_$.[]".contains(c));
        let line_end = at + body[at..].find('\n').unwrap_or(body.len() - at);
        let post = body[at + 1 + field.len()..line_end].trim_start();
        let ternary = post.starts_with('?') && !post.starts_with("?.") && !post.starts_with("??");
        let term = pre.trim_end();
        let in_if = pre.contains("if (")
            && (term.ends_with("if (") || term.ends_with("&&") || term.ends_with("||"))
            && (post.starts_with(')') || post.starts_with("&&") || post.starts_with("||"));
        pre.trim_end().ends_with('!') || ternary || in_if
    })
}

/// The calls of `openPage(` in `code`, its definition not counted.
fn open_page_calls(code: &str) -> usize { code.matches("openPage(").count() - code.matches("function openPage(").count() }

/// D11: an **Open** button, `data-lk-open`, beside Done on the assignment shown, drawn only when that row has `link`
/// (the read model sets it only for a link that would open, D9). The check is on the button's own line, before it
/// (`r.link ? '<button … data-lk-open>Open</button>' : ""`), so an earlier check of the link elsewhere in the function
/// does not count. A click on it opens through `openPage`. Red until T8.
#[test]
fn lockin_draws_open_beside_done_only_when_the_row_has_a_link() {
    let js = lockin_js();
    let work = fn_body(&js, "function workHtml(");
    let at = work.find("data-lk-open").expect("the assignment shown has Open, data-lk-open");
    let start = work[..at].rfind('\n').map_or(0, |i| i + 1);
    let line = &work[start..at + work[at..].find('\n').unwrap_or(work.len() - at)];
    assert!(line.contains("<button") && line.contains(">Open<"), "Open is a button: {line}");
    assert!(work.contains("data-lk-done>Done<"), "beside Done: {work}");
    assert!(checked_before(line, "link", at - start), "Open is drawn only when the row has link, on its own line: {line}");
    assert_eq!(js.lines().filter(|l| l.contains("data-lk-open") && l.contains("<button")).count(), 1, "Lock in draws Open in one place");
    let click = fn_body(&js, "function onClick(");
    let bound = click.lines().find(|l| l.contains("closest(\"[data-lk-open]\")")).expect("a click on Open is bound");
    assert!(bound.contains("openPage("), "a click on Open opens through openPage: {bound}");
}

/// D8, D11: `openPage(row)` is the one way Lock in opens a page. It does nothing for a row with no `link`, sends
/// `open_task_link` with the row's id (never its address), and on a refusal or a failure shows the kit's toast once;
/// the session goes on. Opening a page records nothing (plan §10): no usage event. Red until T8.
#[test]
fn lockin_opens_a_page_through_open_page_with_the_rows_id() {
    let js = lockin_js();
    assert_eq!(js.matches("function openPage(").count(), 1, "one openPage");
    let open = fn_body(&js, "function openPage(");
    let call = open.find("KnowluData.call(\"open_task_link\", ").expect("openPage sends open_task_link");
    assert!(checked_before(open, "link", call), "a row with no link opens nothing (no toast for a task with no page): {open}");
    let arg = fn_body(&open[call..], "{");
    let id = arg.strip_prefix("{ id: ").and_then(|a| a.strip_suffix(" }")).unwrap_or_else(|| panic!("open_task_link takes an id and nothing else: {arg}"));
    assert!(id.ends_with(".id") && !id.contains("link"), "open_task_link names the row's id: {arg}");
    let answer = &open[call..];
    assert!(answer.contains("env.ok"), "the answer's ok decides whether to say anything: {open}");
    assert_eq!(answer.matches("KnowluKit.toast(").count(), 1, "a refusal or failure shows the kit's toast once: {open}");
    assert!(!open.lines().any(is_ev_call), "opening a page records nothing: {open}");
}

/// D11: the page opens by itself once per task start, and only behind the student's own press: on a mount reached
/// from inside the app (never when Lock in is the app's first page, `!ctx.entry`) for the first task, and on Start
/// next for each next one. Never from `update` (a poll), Undo, Done, a break or Hide time. Red until T8.
#[test]
fn lockin_opens_by_itself_only_on_an_in_app_mount_and_on_start_next() {
    let js = lockin_js();
    let mount = fn_body(&js, "mount: function (");
    let first = mount.find("openPage(").expect("a mount from inside the app opens the first task's page");
    assert!(mount[..first].contains("QUEUE = queueFrom("), "it opens the queue's first task: {mount}");
    // The guard is on the call's own line, in an `if (`: `if (!ctx.entry && QUEUE[POS] && QUEUE[POS].link) { openPage(…); }`.
    for (i, _) in mount.match_indices("openPage(") {
        let line = &mount[mount[..i].rfind('\n').map_or(0, |n| n + 1)..i];
        assert!(
            line.contains("if (") && line.contains("!ctx.entry"),
            "never when Lock in is the app's first page (start-up or a reload): the call sits behind `if (!ctx.entry …` on its own line: {mount}"
        );
    }
    let next = fn_body(&js, "function next(");
    let moved = next.find("MODE = \"focus\"").expect("Start next moves on");
    let opened = next.find("openPage(QUEUE[POS])").expect("Start next opens the next task's page");
    assert!(moved < opened, "after the move, so it is the task now shown: {next}");
    let click = fn_body(&js, "function onClick(");
    assert_eq!(
        open_page_calls(&js),
        open_page_calls(mount) + open_page_calls(next) + open_page_calls(click),
        "openPage is called from the in-app mount, Start next and the Open button only"
    );
    for f in ["update: function (", "function undo(", "function finish(", "function takeBreak(", "function skipBreak(", "function toggleHide(", "function draw("] {
        assert!(!fn_body(&js, f).contains("openPage("), "{f} opens a page by itself (spec D11)");
    }
}

/// Plan P13: the router tells a page whether it is the app's first: `entry` in the mount context, carried from
/// `apply`'s `first` through `change` to `mount`, so it is true only for the route the app starts on (a start-up or a
/// reload) and false for every route reached from inside the app. `replace` remounts nothing, so Start next is never
/// an entry (`ui_shell::the_router_replaces_the_address_and_keeps_its_argument`). Red until T8.
#[test]
fn the_router_tells_a_page_whether_it_is_the_first_route() {
    let router = strip_comments(&read("js/router.js"));
    let mount = fn_body(&router, "function mount(");
    let at = mount.find("mod.mount(CENTER, ").expect("the router mounts the page");
    let ctx = fn_body(&mount[at..], "{");
    for key in ["arg: arg", "state: KnowluData.state()", "firstRun: KnowluData.firstRun()", "entry: "] {
        assert!(ctx.contains(key), "the mount context carries {key}: {ctx}");
    }
    let change = fn_body(&router, "function change(");
    assert!(change.contains("mount(NAME, ARG, "), "change passes the entry flag to mount: {change}");
    let apply = fn_body(&router, "function apply(");
    assert!(apply.contains("var first = !STARTED;"), "first is the app's first apply: {apply}");
    assert!(apply.contains("change(r, first)"), "apply passes first as the entry flag: {apply}");
    assert!(!apply.contains("change(r)"), "every route change says whether it is the entry: {apply}");
}
