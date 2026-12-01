"""The minute moves between revisions (v0.4.0 whole-branch review I2; note §4 Shell, Home, Calendar; plan T5, T8, T11).

    python scripts/ui-fixture/checks/t05.py    # 1280x800 light, Home on t08-day and the Calendar on t11-calendar

The engine's `revision` leaves `now` out, so a poll whose revision is unchanged still carries a later minute. The
check sets window.__fixture.now (serve.py's stub then answers `state` with that `now` and the same revision) and polls
through KnowluData.refresh(). It reuses the t08-day and t11-calendar envelopes; it makes none of its own.

  Home (t08-day, now 09:00; ABC 101 10:10 to 11:00, Shift 16:30 to 18:00):
    - 09:00 -> 09:00: a poll with the same minute leaves the band's clock as it was, the same two nodes (S-04);
    - 09:00 -> 09:01: the band's clock and the aside's now mark read 9:01 AM, the mark is the same node (no redraw),
      the revision on screen is the same, and no KnowluData.on listener ran;
    - 09:01 -> 11:30: the clock reads 11:30 AM, ABC 101 is past ("1 earlier"), Shift is next with the now mark above
      it, and keyboard focus stays on Remove from my day.
  Calendar (t11-calendar):
    - 09:00 -> 11:30: today's now line and the gutter's now label move to 11:30 (11.5 h), ABC 101 Lecture turns past,
      the grid is the same node (no repaint) and focus stays on the focused block.
  Calendar at midnight (t11-calendar, the week of Mon Aug 24; S-05):
    - 23:58 Fri -> 00:02 Sat, the same revision (the poll path): Sat Aug 29 is today alone, the now line and label
      read 12:02 AM, Friday's blocks are past, the Calendar reads your_week once more, the week shown stays, no on
      listener ran;
    - 00:02 Sat -> 00:01 Sun with a new revision (window.__fixture.revision; the update path): Sun Aug 30 is today
      alone at 12:01 AM, the Calendar reads your_week once more, on listeners ran once.
    The week-setup check also reads your_week once a launch, so the Calendar's reads are counted from the launch's.

No console or page error at any step. Exit 1 on any failure.
"""
import json
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
FIX = HERE.parent
sys.path.insert(0, str(FIX))
import serve  # noqa: E402

SIZE = (1280, 800)

HOME = """() => {
  const txt = (el) => el ? el.textContent.replace(/\\s+/g, ' ').trim() : '';
  const vis = (el) => !!el && !el.closest('[hidden]') && el.getClientRects().length > 0;
  const mark = document.querySelector('#ha-sched .ha-now');
  const after = mark ? mark.nextElementSibling : null;
  const next = document.querySelector('#ha-sched .ha-sc.is-next');
  const f = document.activeElement;
  return {
    clock: Array.from(document.getElementById('clock').children).map(txt).join(' '),
    now: txt(mark),
    before: after ? after.getAttribute('data-from') : null,
    next: next ? next.getAttribute('data-from') : null,
    past: Array.from(document.querySelectorAll('#ha-sched .ha-sc.is-past')).map(li => li.getAttribute('data-from')),
    early: vis(document.querySelector('[data-early]')) ? txt(document.querySelector('[data-early]')) : null,
    sameMark: !!mark && mark === window.__t05mark,
    focus: f ? f.getAttribute('data-lane-remove') : null,
    rev: KnowluData.state() ? KnowluData.state().revision : null,
    painted: window.__t05on
  };
}"""

CAL = """() => {
  const today = document.querySelector('#cal-wk .day.is-today');
  const line = today ? today.querySelector('.now') : null;
  const label = document.querySelector('#cal-wk .hl.is-now');
  const abc = Array.from(today ? today.querySelectorAll('.blk') : []).find(b => (b.querySelector('.blk-nm') || {}).textContent === 'ABC 101 Lecture');
  return {
    clock: Array.from(document.getElementById('clock').children).map(c => c.textContent).join(' '),
    line: line ? line.style.getPropertyValue('--now') : null,
    label: label ? label.textContent : null,
    labelAt: label ? label.style.getPropertyValue('--h') : null,
    abcPast: abc ? abc.classList.contains('is-past') : null,
    sameGrid: !!window.__t05grid && document.querySelector('#cal-wk .day.is-today') === window.__t05grid,
    focus: document.activeElement === window.__t05focus && !!window.__t05focus,
    painted: window.__t05on
  };
}"""


MIDNIGHT = """() => {
  const today = document.querySelector('#cal-wk .day.is-today');
  const line = today ? today.querySelector('.hcell > .now') : null;
  const label = document.querySelector('#cal-wk .hl.is-now');
  const fri = Array.from(document.querySelectorAll('#cal-wk .day[data-date="2026-08-28"] .blk'));
  return {
    today: today ? today.getAttribute('data-date') : null,
    todays: document.querySelectorAll('#cal-wk .day.is-today').length,
    current: Array.from(document.querySelectorAll('#cal-wk .dn[aria-current="date"]')).map(p => p.closest('.day').getAttribute('data-date')),
    lines: document.querySelectorAll('#cal-wk .hcell > .now').length,
    line: line ? line.style.getPropertyValue('--now') : null,
    label: label ? label.textContent : null,
    labelAt: label ? label.style.getPropertyValue('--h') : null,
    friBlocks: fri.length,
    friPast: fri.length > 0 && fri.every(b => b.classList.contains('is-past')),
    weeks: window.__fixture.calls.filter(c => c.cmd === 'your_week').length,
    from: document.getElementById('cal-wk').getAttribute('data-from'),
    painted: window.__t05on
  };
}"""


def ready(page, base, set_name, route, view):
    page.goto("%sindex.html?set=%s#%s" % (base, set_name, route))
    page.wait_for_function("() => window.__fixture && window.__fixture.events.indexOf('ui-ready') >= 0", timeout=10000)
    page.wait_for_function("() => window.__fixture.calls.some(c => c.cmd === 'state' && c.args.view === %s)" % json.dumps(view), timeout=10000)
    page.wait_for_timeout(500)
    page.evaluate("() => { window.__t05on = 0; KnowluData.on(function () { window.__t05on += 1; }); }")


def tick(page, now):
    page.evaluate("(n) => { window.__fixture.now = n; return KnowluData.refresh(); }", now)
    page.wait_for_timeout(300)


def home(page, base, fails):
    ready(page, base, "t08-day", "home", "today")
    page.wait_for_selector("#center .home #ha-sched .ha-now", timeout=5000)
    p = page.evaluate(HOME)
    if p["clock"] != "Fri Aug 28 9 AM" or p["now"] != "9 AM" or p["next"] != "10:10" or p["before"] != "10:10":
        fails.append("Home at 09:00: %s" % p)
    rev = p["rev"]
    # S-04: a poll whose minute is unchanged leaves the band's clock as it is (the same two nodes), not rebuilt
    page.evaluate("() => { window.__t05clock = Array.from(document.getElementById('clock').children); }")
    tick(page, "2026-08-28T09:00")
    kept = page.evaluate("() => { const k = Array.from(document.getElementById('clock').children); return k.length === 2 && k.every((c, i) => c === window.__t05clock[i]); }")
    if not kept:
        fails.append("a poll with the same minute rebuilt the band's clock (new nodes)")
    page.evaluate("() => { window.__t05mark = document.querySelector('#ha-sched .ha-now'); }")
    tick(page, "2026-08-28T09:01")
    p = page.evaluate(HOME)
    if p["clock"] != "Fri Aug 28 9:01 AM":
        fails.append("the band's clock reads %r after a poll at 09:01 with the same revision" % p["clock"])
    if p["now"] != "9:01 AM":
        fails.append("Home's now mark reads %r after a poll at 09:01" % p["now"])
    if not p["sameMark"]:
        fails.append("a minute with nothing past redrew the schedule (the now mark is a new node)")
    if p["rev"] != rev or p["painted"]:
        fails.append("an unchanged revision repainted: revision %r -> %r, on listeners ran %r times" % (rev, p["rev"], p["painted"]))
    page.focus("[data-lane-remove]")
    tick(page, "2026-08-28T11:30")
    p = page.evaluate(HOME)
    if p["clock"] != "Fri Aug 28 11:30 AM":
        fails.append("the band's clock reads %r after a poll at 11:30" % p["clock"])
    if p["now"] != "11:30 AM" or p["before"] != "16:30" or p["next"] != "16:30":
        fails.append("at 11:30 the now mark reads %r above %r and the next block is %r, want 11:30 AM above Shift (16:30)" % (p["now"], p["before"], p["next"]))
    if p["past"] != ["10:10"] or p["early"] != "1 earlier":
        fails.append("at 11:30 ABC 101 is not past: past %s, early %r" % (p["past"], p["early"]))
    if p["focus"] != "fixture:lane-1":
        fails.append("focus left Remove from my day when the minute moved (now on %r)" % p["focus"])
    if p["painted"]:
        fails.append("on listeners ran %r times with no new revision" % p["painted"])


def calendar(page, base, fails):
    ready(page, base, "t11-calendar", "calendar", "all")
    page.wait_for_selector("#cal-wk .day.is-today .now", timeout=5000)
    p = page.evaluate(CAL)
    if p["line"] != "9" or p["label"] != "9 AM" or p["abcPast"] is not False:
        fails.append("Calendar at 09:00: %s" % p)
    page.evaluate("() => { window.__t05grid = document.querySelector('#cal-wk .day.is-today'); const b = window.__t05grid.querySelector('.blk-b'); b.focus(); window.__t05focus = b; }")
    tick(page, "2026-08-28T11:30")
    p = page.evaluate(CAL)
    if p["line"] != "11.5" or p["labelAt"] != "11.5" or p["label"] != "11:30 AM":
        fails.append("the Calendar's now line did not move to 11:30: line %r, label %r at %r" % (p["line"], p["label"], p["labelAt"]))
    if p["abcPast"] is not True:
        fails.append("ABC 101 Lecture (10:10 to 11:00) is not past at 11:30")
    if not p["sameGrid"]:
        fails.append("the minute repainted the Calendar's grid")
    if not p["focus"]:
        fails.append("focus left the focused block when the minute moved")
    if p["painted"]:
        fails.append("on listeners ran %r times with no new revision" % p["painted"])


def midnight(page, base, fails):
    """S-05: the Calendar crosses midnight on a poll with the same revision (nowMoved) and on one with a new revision
    (update): today's column, the now line and label, yesterday's blocks and one your_week read per new day."""
    ready(page, base, "t11-calendar", "calendar", "all")
    page.wait_for_selector("#cal-wk .day.is-today .now", timeout=5000)
    # your_week is also read once a launch by the week-setup check (weeksetup.js), so the Calendar's reads are counted
    # from what the launch read
    w0 = page.evaluate(MIDNIGHT)["weeks"]
    tick(page, "2026-08-28T23:58")
    p = page.evaluate(MIDNIGHT)
    if p["today"] != "2026-08-28" or p["label"] != "11:58 PM" or p["weeks"] != w0 or p["from"] != "2026-08-24":
        fails.append("Calendar at 23:58 on Fri Aug 28 (your_week read %d at launch): %s" % (w0, p))
    # the same revision, a minute past midnight: only now moved, so the poll path (nowMoved) turns the day
    tick(page, "2026-08-29T00:02")
    p = page.evaluate(MIDNIGHT)
    if p["today"] != "2026-08-29" or p["todays"] != 1 or p["current"] != ["2026-08-29"] or p["lines"] != 1:
        fails.append("after midnight (same revision) today is %r (%d today columns, aria-current %s, %d now lines), want Sat Aug 29 alone" % (p["today"], p["todays"], p["current"], p["lines"]))
    if p["line"] != "0.0333" or p["labelAt"] != "0.0333" or p["label"] != "12:02 AM":
        fails.append("after midnight (same revision) the now line is %r, the label %r at %r, want 12:02 AM at 0.0333" % (p["line"], p["label"], p["labelAt"]))
    if not p["friPast"]:
        fails.append("after midnight Fri Aug 28's %d blocks are not all past" % p["friBlocks"])
    if p["weeks"] != w0 + 1:
        fails.append("the new day read your_week %d times, want once" % (p["weeks"] - w0))
    if p["from"] != "2026-08-24":
        fails.append("the week shown moved to %r on its own" % p["from"])
    if p["painted"]:
        fails.append("on listeners ran %r times with no new revision" % p["painted"])
    # a new revision a minute past the next midnight: the update path turns the day, and your_week is read once
    page.evaluate("() => { window.__fixture.revision = 'fixture-next-day'; }")
    tick(page, "2026-08-30T00:01")
    p = page.evaluate(MIDNIGHT)
    if p["today"] != "2026-08-30" or p["todays"] != 1 or p["current"] != ["2026-08-30"] or p["lines"] != 1:
        fails.append("after midnight (new revision) today is %r (%d today columns, aria-current %s, %d now lines), want Sun Aug 30 alone" % (p["today"], p["todays"], p["current"], p["lines"]))
    if p["line"] != "0.0167" or p["labelAt"] != "0.0167" or p["label"] != "12:01 AM":
        fails.append("after midnight (new revision) the now line is %r, the label %r at %r, want 12:01 AM at 0.0167" % (p["line"], p["label"], p["labelAt"]))
    if p["weeks"] != w0 + 2:
        fails.append("the second new day read your_week %d times, want once" % (p["weeks"] - w0 - 1))
    if p["painted"] != 1:
        fails.append("the new revision told on listeners %r times, want once" % p["painted"])


def main():
    from playwright.sync_api import sync_playwright
    server, base = serve.start()
    total = failed = 0
    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(channel="msedge", headless=True)
            for name, fn in [("home", home), ("calendar", calendar), ("midnight", midnight)]:
                total += 1
                fails, errors = [], []
                ctx = browser.new_context(viewport={"width": SIZE[0], "height": SIZE[1]}, color_scheme="light", service_workers="block")
                page = ctx.new_page()
                page.on("console", lambda m: errors.append("console: %s" % m.text) if m.type == "error" else None)
                page.on("pageerror", lambda e: errors.append("pageerror: %s" % e))
                try:
                    fn(page, base, fails)
                except Exception as e:  # a timeout is a failure of this page, not of the run
                    fails.append("%s: %s" % (type(e).__name__, str(e).splitlines()[0]))
                ctx.close()
                fails += errors
                label = "t05 %s %dx%d light" % (name, SIZE[0], SIZE[1])
                if fails:
                    failed += 1
                    print("FAIL " + label)
                    for f in fails:
                        print("     " + f)
                else:
                    print("ok   " + label)
            browser.close()
    finally:
        server.shutdown()
    print("%d of %d passed" % (total - failed, total))
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
