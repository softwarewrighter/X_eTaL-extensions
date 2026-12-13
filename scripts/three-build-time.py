#!/usr/bin/env python3
"""How long the three extension's live page takes to build a city, as
headless Chrome runs it: the page's own figure ("seed N: C calls from
X_eTaL in M ms" -- X_eTaL's run, which hands the calls to the player and
so includes the player making the scene), for each seed, several loads
each, the median and the range.

    scripts/three-build-time.py [--dir DIR] [--runs N] [SEED ...]

DIR is a built page (default extensions/three/web/dist, `just ext three
live`); it is served on this repository's port, 8470, which must be
free. Chrome runs headless with a throwaway profile, never a window and
never the user's profile (CLAUDE.md rule 13). Set CHROME to choose the
browser; ANGLE (default metal) its GPU backend.
"""

import argparse
import json
import os
import pathlib
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
PORT = 8470
FIGURE = re.compile(r"seed (\d+): (\d+) calls from X_eTaL in (\d+) ms")


def chrome():
    for c in (os.environ.get("CHROME"), "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
              "google-chrome", "chromium"):
        if c and (os.access(c, os.X_OK) or shutil.which(c)):
            return c
    sys.exit("three-build-time: no Chrome (set CHROME)")


def up(url):
    try:
        urllib.request.urlopen(url, timeout=1)
        return True
    except OSError:
        return False


def figure(browser, url, profile):
    """One load of the page: (calls, ms) as the page says, or None.
    Chrome is driven over the DevTools protocol on a pipe (no port):
    the page is asked for the figure (#seed's data-built) until it is
    there, in real time, so the page's own clock is not frozen."""
    r_cmd, w_cmd = os.pipe()  # we write commands, Chrome reads fd 3
    r_out, w_out = os.pipe()  # Chrome writes fd 4, we read

    def fds():
        # through fresh numbers first, so neither lands on the other's
        # place; dup2 onto 3 and 4 leaves them open across exec
        a, b = os.dup(r_cmd), os.dup(w_out)
        os.dup2(a, 3)
        os.dup2(b, 4)

    proc = subprocess.Popen(
        [browser, "--headless=new", f"--use-angle={os.environ.get('ANGLE', 'metal')}", "--enable-gpu",
         "--ignore-gpu-blocklist", "--no-first-run", "--no-default-browser-check",
         f"--user-data-dir={profile}", "--window-size=1280,720", "--remote-debugging-pipe", "about:blank"],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, preexec_fn=fds, close_fds=False)
    os.close(r_cmd)
    os.close(w_out)
    out = os.fdopen(r_out, "rb")
    ids = iter(range(1, 1 << 30))
    buf = b""

    def call(method, session=None, **params):
        nonlocal buf
        i = next(ids)
        msg = {"id": i, "method": method, "params": params}
        if session:
            msg["sessionId"] = session
        os.write(w_cmd, json.dumps(msg).encode() + b"\0")
        while True:
            while b"\0" not in buf:
                chunk = out.read1(65536)
                if not chunk:
                    raise RuntimeError("Chrome closed the pipe")
                buf += chunk
            line, buf = buf.split(b"\0", 1)
            reply = json.loads(line)
            if reply.get("id") == i:
                return reply.get("result", {})

    try:
        target = call("Target.createTarget", url=url)["targetId"]
        session = call("Target.attachToTarget", targetId=target, flatten=True)["sessionId"]
        deadline = time.time() + 60
        while time.time() < deadline:
            got = call("Runtime.evaluate", session,
                       expression="(document.getElementById('seed') || {dataset: {}}).dataset.built || ''",
                       returnByValue=True)
            m = FIGURE.search(got.get("result", {}).get("value", ""))
            if m:
                return int(m.group(2)), int(m.group(3))
            time.sleep(0.2)
        return None
    finally:
        try:
            call("Browser.close")
        except (OSError, RuntimeError):
            pass
        os.close(w_cmd)
        out.close()
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--dir", default=str(ROOT / "extensions/three/web/dist"))
    ap.add_argument("--runs", type=int, default=7)
    ap.add_argument("seeds", nargs="*", type=int, default=[7, 8, 42])
    a = ap.parse_args()
    site = pathlib.Path(a.dir)
    if not (site / "index.html").exists():
        sys.exit(f"three-build-time: no page in {site}: just ext three live")
    base = f"http://127.0.0.1:{PORT}/"
    if up(base):
        sys.exit(f"three-build-time: port {PORT} is in use: stop what serves it")
    browser = chrome()
    server = subprocess.Popen([sys.executable, "-m", "http.server", str(PORT), "--bind", "127.0.0.1",
                               "-d", str(site)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    tmp = tempfile.mkdtemp(prefix="three-build-time-")
    try:
        for _ in range(50):
            if up(base):
                break
            time.sleep(0.1)
        for seed in a.seeds:
            got = [figure(browser, f"{base}?seed={seed}&hud=0", f"{tmp}/p{seed}-{i}") for i in range(a.runs)]
            ms = [g[1] for g in got if g]
            if not ms:
                print(f"seed {seed}: the page gave no figure")
                continue
            calls = {g[0] for g in got if g}
            print(f"seed {seed}: {'/'.join(map(str, sorted(calls)))} calls, median {statistics.median(ms):.0f} ms"
                  f" (min {min(ms)}, max {max(ms)}, {len(ms)} of {a.runs} loads)")
    finally:
        server.terminate()
        server.wait()
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
