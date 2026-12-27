"""Tests of download.py and of the sums in web/vendor.py, with a small server on this computer and no network.
Nothing really waits: the pauses only move a clock of the test. Original code."""

import contextlib
import http.server
import io
import os
import pathlib
import sys
import tempfile
import threading

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "web")]
import download  # noqa: E402
import vendor  # noqa: E402

os.environ["no_proxy"] = "*"
BODY = b"a font" * 1000


class Server(http.server.BaseHTTPRequestHandler):
    """Gives the answers of `plan` one after the other: a status, "short" (ends too early) or "lost" (no answer)."""

    plan, asked = [], 0

    def do_GET(self):
        Server.asked += 1
        step = Server.plan.pop(0)
        self.close_connection = True
        if step == "lost":
            return
        self.send_response(200 if step == "short" else step)
        self.send_header("Content-Length", str(len(BODY)))
        self.end_headers()
        self.wfile.write(BODY[:100] if step == "short" else BODY)

    def log_message(self, *_):
        pass


class Clock:
    def __init__(self):
        self.now, self.pauses = 0, []

    def sleep(self, seconds):
        self.pauses.append(seconds)
        self.now += seconds


def run(address, plan, work, slow=0):
    """(what `work` gives, or the message it ends with; how often the server was asked; the pauses)"""
    Server.plan, Server.asked, clock = list(plan), 0, Clock()

    def tick():
        clock.now += slow
        return clock.now

    with contextlib.redirect_stderr(io.StringIO()):
        try:
            got = work(address, clock.sleep, tick)
        except SystemExit as end:
            got = str(end)
    return got, Server.asked, clock.pauses


def fetch(address, sleep, clock):
    return download.download(address, sleep=sleep, clock=clock)


def test_tries(address):
    assert run(address, [200], fetch) == (BODY, 1, [])
    assert run(address, [503, 200], fetch) == (BODY, 2, [2])
    assert run(address, [500, "lost", "short", 502, 200], fetch) == (BODY, 5, [2, 6, 18, 54])
    got, asked, pauses = run(address, [503] * 9, fetch)
    assert "tried 5 times" in got and "503" in got and asked == 5, got
    assert pauses == sorted(set(pauses)) and sum(pauses) < download.SECONDS, "the pauses grow"


def test_no_second_try(address):
    for status in (404, 403):
        got, asked, pauses = run(address, [status, 200], fetch)
        assert str(status) in got and "tried 1 time:" in got and (asked, pauses) == (1, []), got


def test_time(address):
    got, asked, pauses = run(address, [503] * 9, fetch, slow=20)
    assert "not downloaded" in got and asked < 5 and sum(pauses) < download.SECONDS, "three minutes are the end"


def test_refused():
    with http.server.HTTPServer(("127.0.0.1", 0), Server) as closed:
        port = closed.server_port
    got, _, pauses = run(f"http://127.0.0.1:{port}/", [], fetch)
    assert "tried 5 times" in got and len(pauses) == 4, got


def test_sum(address):
    """The sum decides: a file that came whole and is another one is refused at once, and is not kept."""
    real = vendor.download
    with tempfile.TemporaryDirectory() as folder:
        cache = pathlib.Path(folder)

        def take(expected):
            def work(url, sleep, clock):
                vendor.download = lambda u, most: real(u, most, sleep, clock)
                return vendor.fetched(cache, url, "font", expected)
            return work

        try:
            got, asked, _ = run(address, [200, 200], take(vendor.checksum(b"another font")))
            assert "SHA-512" in got and asked == 1 and not any(cache.iterdir()), got
            got, asked, _ = run(address, [503, 200], take(vendor.checksum(BODY)))
            assert asked == 2 and got.read_bytes() == BODY
        finally:
            vendor.download = real


if __name__ == "__main__":
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Server) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        here = f"http://127.0.0.1:{server.server_port}/font"
        for test in (test_tries, test_no_second_try, test_time, test_sum):
            test(here)
        test_refused()
        server.shutdown()
    print("test_download: ok")
