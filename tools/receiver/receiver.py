#!/usr/bin/env python3
"""Play-log receiver: the game POSTs new events.log lines here; they land in a SQLite file.

Runs on the homeserver, bound to its Tailscale address only. Query with sqlite3 or duckdb.
Production moves to PostHog (docs/adr/0002-play-log-receiver-now-posthog-later.md).
"""
import os
import sqlite3
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

MAX_BODY = 4 << 20


def open_db(path):
    db = sqlite3.connect(path, check_same_thread=False)
    db.execute(
        "create table if not exists events (install text, ms integer, event text, fields text,"
        " unique (install, ms, event, fields))"
    )
    return db


def store(db, install, body):
    """Insert each `unix_ms event k=v ...` line; resent lines are ignored. Returns rows added."""
    rows = []
    for line in body.decode("utf-8", "replace").splitlines():
        parts = line.split(" ", 2)
        if len(parts) >= 2 and parts[0].isdigit():
            rows.append((install, int(parts[0]), parts[1], parts[2].strip() if len(parts) > 2 else ""))
    before = db.total_changes
    with db:
        db.executemany("insert or ignore into events values (?, ?, ?, ?)", rows)
    return db.total_changes - before


class Handler(BaseHTTPRequestHandler):
    timeout = 15  # a stalled peer must not hold a thread forever

    def do_POST(self):
        install = self.headers.get("X-Install", "")
        n = int(self.headers.get("Content-Length") or 0)
        if self.path != "/events" or not install.isalnum() or not 0 < n <= MAX_BODY:
            self.send_error(400)
            return
        added = store(self.server.db, install, self.rfile.read(n))
        self.send_response(200)
        self.end_headers()
        self.wfile.write(f"{added}\n".encode())


if __name__ == "__main__":
    host, port = sys.argv[1], int(sys.argv[2])
    server = ThreadingHTTPServer((host, port), Handler)
    server.db = open_db(os.path.expanduser(sys.argv[3]))
    server.serve_forever()
