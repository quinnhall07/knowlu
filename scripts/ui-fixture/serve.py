"""Serve the new page with a stub host, for the fixture harness (v0.4.0 plan T5c, note §8 M12).

Binds 127.0.0.1 on a port the OS picks (port 0) and serves:

  /index.html?set=<set>       the shipped document from app/static, with one <script> added at the top of
                              <head>: the stub below, which loads before prefs.js
  /<path>                     any other file under app/static, unchanged
  /__fixture__/stub.js        the stub host (STUB, below)
  /__fixture__/envelopes/...  the staged envelopes (envelopes/<set>-{today,all}.json, <set>-answers.json)

The stub stands in for Tauri's window.__TAURI__: core.invoke answers from the named envelope set and records every
call in window.__fixture.calls; event.emit records in window.__fixture.events; window.getCurrentWindow() is a window
that does nothing. Setting window.__fixture.now (a check's) makes every state answer carry that `now` with the
envelope's revision unchanged, as a later poll of an unchanged vault does (checks/t05.py); setting
window.__fixture.revision as well makes every state answer carry that revision, as a poll of a changed vault does. It freezes Date at 2026-08-28T09:00 local (the surface oracle's pinned now), so every date word is
the same on any day. Every answer carries the app's CSP from app/tauri.conf.json, with only connect-src widened by
'self' for the stub's own fetches (csp(), below). Nothing here is shipped, and nothing is written under app/static.

    python scripts/ui-fixture/serve.py [--set base-courses]   # prints the URL; Ctrl+C stops it
"""
import argparse
import http.server
import json
import os
import pathlib
import threading
import urllib.parse

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parent.parent
# The page's root (T23, the swap, moved it here from app/static/next).
ROOT = REPO / "app" / "static"
ENVELOPES = HERE / "envelopes"
CONF = REPO / "app" / "tauri.conf.json"


def csp():
    """The app's own Content-Security-Policy, read from tauri.conf.json (app.security.csp), with one widening: 'self' in
    connect-src, because the stub fetches its envelopes from this server (the app's IPC needs no fetch of ours). Every
    other directive is the shipped one, so a page change the app's CSP denies fails here too (whole-branch review M2)."""
    policy = json.loads(CONF.read_text(encoding="utf-8"))["app"]["security"]["csp"]
    out, widened = [], False
    for d in (x.strip() for x in policy.split(";")):
        if not d:
            continue
        if d.split()[0] == "connect-src":
            d += " 'self'"
            widened = True
        out.append(d)
    if not widened:
        raise SystemExit("tauri.conf.json's CSP names no connect-src to widen for the stub")
    return "; ".join(out)


CSP = csp()

STUB = r"""
(function () {
  "use strict";
  var RealDate = Date;
  var FIXED = new RealDate(2026, 7, 28, 9, 0, 0, 0).getTime();
  function FixedDate() {
    if (!(this instanceof FixedDate)) { return new RealDate(FIXED).toString(); }
    if (!arguments.length) { return new RealDate(FIXED); }
    var args = [null].concat(Array.prototype.slice.call(arguments));
    return new (Function.prototype.bind.apply(RealDate, args))();
  }
  FixedDate.prototype = RealDate.prototype;
  FixedDate.now = function () { return FIXED; };
  FixedDate.parse = RealDate.parse;
  FixedDate.UTC = RealDate.UTC;
  window.Date = FixedDate;

  var SET = new URLSearchParams(location.search).get("set") || "base-courses";
  var F = window.__fixture = { set: SET, calls: [], events: [], window: [], now: null, revision: null };
  var cache = {};
  function load(name) {
    if (!cache[name]) {
      cache[name] = fetch("__fixture__/envelopes/" + name + ".json").then(function (r) { return r.ok ? r.json() : null; });
    }
    return cache[name];
  }
  function copy(x) { return x == null ? x : JSON.parse(JSON.stringify(x)); }
  var DEFAULTS = {
    launch_state: { ok: true, error: null, mode: "console" },
    grades_status: { ok: true, available: false, reason: "not connected", connected: false, signed_out: false, host: null, fetched_at: null, hidden: false },
    mail_status: { ok: true, error: null, mailboxes: [] },
    privacy_status: { ok: true, error: null, current: "2026-10-20", recorded: "2026-10-20", needs_accept: false },
    ui_event: { ok: true, error: null },
    mark_seen: { ok: true, error: null, seen_at: "2026-08-28T14:00:00Z" }
  };
  function answer(cmd, args) {
    return load(SET + "-answers").then(function (staged) {
      if (staged && Object.prototype.hasOwnProperty.call(staged, cmd)) { return copy(staged[cmd]); }
      var view = args && typeof args.view === "string" ? args.view : null;
      if (cmd === "state" || (view && cmd !== "ui_event")) {
        return load(SET + "-" + (view === "all" ? "all" : "today")).then(function (env) {
          if (!env) { return { ok: false, error: "no envelope staged for " + SET, state: null }; }
          var out = copy(env);
          /* a check moves the minute with the revision unchanged, as the engine's revision leaves now out (I2) */
          if (F.now && out.state) { out.state.now = F.now; }
          /* and a check that sets a revision stands for a vault that changed (a new day re-ranks it) */
          if (F.revision && out.state) { out.state.revision = F.revision; }
          return out;
        });
      }
      if (Object.prototype.hasOwnProperty.call(DEFAULTS, cmd)) { return copy(DEFAULTS[cmd]); }
      return { ok: false, error: "not staged in the fixture harness: " + cmd };
    });
  }
  function invoke(cmd, args) {
    F.calls.push({ cmd: cmd, args: copy(args || {}) });
    return answer(cmd, args || {});
  }
  function quiet(name) { return function () { F.window.push(name); return Promise.resolve(); }; }
  var win = {
    minimize: quiet("minimize"),
    toggleMaximize: quiet("toggleMaximize"),
    close: quiet("close"),
    setTheme: quiet("setTheme"),
    isMaximized: function () { F.window.push("isMaximized"); return Promise.resolve(false); },
    onResized: function () { return Promise.resolve(function () {}); }
  };
  window.__TAURI__ = {
    core: { invoke: invoke },
    event: {
      emit: function (name) { F.events.push(name); return Promise.resolve(); },
      listen: function () { return Promise.resolve(function () {}); }
    },
    window: { getCurrentWindow: function () { return win; } }
  };
})();
"""

STUB_TAG = '<script src="__fixture__/stub.js"></script>'

# Content types by suffix, fixed here: the Windows registry's guesses vary by machine.
TYPES = {
    ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8",
    ".json": "application/json; charset=utf-8", ".svg": "image/svg+xml", ".png": "image/png",
    ".ttf": "font/ttf", ".woff": "font/woff", ".woff2": "font/woff2", ".md": "text/plain; charset=utf-8", ".txt": "text/plain; charset=utf-8",
}


class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def send_bytes(self, body, ctype):
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Security-Policy", CSP)
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        path = urllib.parse.urlsplit(self.path).path
        if path in ("/", "/index.html"):
            html = (ROOT / "index.html").read_text(encoding="utf-8")
            html = html.replace("<head>", "<head>\n" + STUB_TAG, 1)
            return self.send_bytes(html.encode("utf-8"), "text/html; charset=utf-8")
        if path == "/__fixture__/stub.js":
            return self.send_bytes(STUB.encode("utf-8"), "text/javascript; charset=utf-8")
        if path.startswith("/__fixture__/envelopes/"):
            name = path.rsplit("/", 1)[1]
            base = os.path.realpath(ENVELOPES)
            # The cheap checks first, so a \\host name never reaches realpath; then realpath and a prefix
            # check, the shape CodeQL's path-injection query reads as a guard.
            safe = name.endswith(".json") and "\\" not in name and ":" not in name
            target = os.path.realpath(os.path.join(base, name)) if safe else ""
            if safe and target.startswith(base + os.sep) and os.path.isfile(target):
                with open(target, "rb") as f:
                    return self.send_bytes(f.read(), "application/json; charset=utf-8")
            if name.endswith("-answers.json"):
                return self.send_bytes(b"{}", "application/json; charset=utf-8")  # a set with no staged answers
            return self.send_error(404)
        if path == "/favicon.ico":
            return self.send_bytes(b"", "image/x-icon")  # the browser's own probe; the app has no favicon
        rel = urllib.parse.unquote(path.lstrip("/"))
        # No backslash, drive colon or leading slash ever reaches realpath: on Windows a \\host path
        # would open an SMB connection before the prefix check refused it (review 2026-11-19).
        if "\\" in rel or ":" in rel or rel.startswith("/"):
            return self.send_error(404)
        base = os.path.realpath(ROOT)
        target = os.path.realpath(os.path.join(base, rel))
        if not target.startswith(base + os.sep) or not os.path.isfile(target):
            return self.send_error(404)
        ctype = TYPES.get(os.path.splitext(target)[1].lower(), "application/octet-stream")
        with open(target, "rb") as f:
            return self.send_bytes(f.read(), ctype)


class Server(http.server.ThreadingHTTPServer):
    # The page asks for about sixty files at once; the stdlib's backlog of 5 refuses some of them.
    request_queue_size = 128
    daemon_threads = True


def start():
    """Start the server on 127.0.0.1:0 in a daemon thread; returns (server, base URL)."""
    server = Server(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    host, port = server.server_address[:2]
    return server, "http://%s:%d/" % (host, port)


def main():
    ap = argparse.ArgumentParser(description="Serve the new page with the fixture stub on 127.0.0.1.")
    ap.add_argument("--set", default="base-courses", help="the envelope set to answer from")
    args = ap.parse_args()
    server, base = start()
    print("%sindex.html?set=%s#home" % (base, args.set), flush=True)
    try:
        threading.Event().wait()
    except KeyboardInterrupt:
        server.shutdown()


if __name__ == "__main__":
    main()
