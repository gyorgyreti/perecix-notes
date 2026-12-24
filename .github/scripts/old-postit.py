"""A stand-in for the old Post-it program in the Windows trial: the part of its local HTTP API that Perecix Notes uses
when it takes over (version, sync, notes, shutdown), on the notes.json next to it. Runs under pythonw, without a window."""
import json
import threading
import time
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

NOTES = Path(__file__).resolve().parent / "notes.json"


class Handler(BaseHTTPRequestHandler):
    def reply(self, data):
        body = json.dumps(data).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        answers = {"/api/version": lambda: {"version": "1.3", "arrange_modes": ["grid"]}, "/api/sync": lambda: {"email": ""},
                   "/api/notes": lambda: {"notes": json.loads(NOTES.read_text(encoding="utf-8"))}}
        if self.path in answers:
            self.reply(answers[self.path]())
        else:
            self.send_error(404)

    def do_POST(self):
        data = json.loads(self.rfile.read(int(self.headers.get("Content-Length") or 0)) or b"{}")
        if self.path == "/api/notes":
            notes = json.loads(NOTES.read_text(encoding="utf-8"))
            note = {**notes[0], **data, "id": uuid.uuid4().hex[:8], "updated": time.time()}
            NOTES.write_text(json.dumps([*notes, note]), encoding="utf-8")
            self.reply(note)
        elif self.path == "/api/shutdown":
            self.reply({"ok": True})
            threading.Thread(target=self.server.shutdown).start()
        else:
            self.send_error(404)

    def log_message(self, *_):  # pythonw has no console to write to
        pass


ThreadingHTTPServer(("127.0.0.1", 8765), Handler).serve_forever()
