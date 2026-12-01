"""Deterministic ConnectWise/Ollama stand-in for worker-check.sh: answers by path and query,
appends every request (method, path with query, body) to the log file given as argv[2].
Slow answers for the soft time limit scenarios: a ticket POST naming `cw-slow` and an LLM call
naming `llm-slow` answer after SLOW seconds; an LLM call naming `llm-trickle` sends its body one
byte at a time over TRICKLE seconds (each read stays under the request timeout)."""

import json
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import unquote_plus

SLOW = 4.0
TRICKLE = 24.0

PORT = int(sys.argv[1])
LOG = sys.argv[2]
API = "/v4_6_release/apis/3.0"


def answer(method: str, path: str, body: str) -> tuple[int, object]:
    query = unquote_plus(path.split("?", 1)[1]) if "?" in path else ""
    route = path.split("?", 1)[0].removeprefix(API)
    if method == "POST" and route == "/api/generate":
        return 200, {"response": "  Check the disk.  "}
    if method == "GET" and route == "/service/tickets":
        if "web-upd" in query:
            return 200, [{"id": 6001, "summary": "Alert: web-upd", "company": {"id": 250}}]
        return 200, []
    if method == "POST" and route == "/service/tickets":
        if "web-fail" in body:
            return 503, {"message": "upstream down"}
        if "TIMEOUT" in body:
            return 201, {"id": 7001}
        return 201, {"id": 5001, "company": {"id": 250}}
    if method == "GET" and route == "/service/tickets/7002":
        return 200, {"id": 7002, "closedFlag": False}
    if method == "GET" and route.startswith("/service/tickets/"):
        return 404, {"message": "not found"}
    if method == "PATCH" and route.startswith("/service/tickets/"):
        return 200, {}
    if method == "POST" and route.endswith("/notes"):
        return 201, {"id": 1}
    if method == "GET" and route == "/service/boards":
        return 200, [{"id": 1, "name": "Service Board"}, {"id": 2, "name": "Ops"}]
    if method == "GET" and route == "/service/priorities":
        return 200, [{"id": 3, "name": "Priority 3"}]
    if method == "GET" and route == "/service/boards/1/statuses":
        return 200, [{"id": 11, "name": "New"}]
    return 404, {"message": "unknown"}


class Handler(BaseHTTPRequestHandler):
    def _handle(self) -> None:
        length = int(self.headers.get("Content-Length") or 0)
        body = self.rfile.read(length).decode("utf-8") if length else ""
        status, payload = answer(self.command, self.path, body)
        with open(LOG, "a", encoding="utf-8") as fh:
            fh.write(json.dumps({"method": self.command, "path": self.path, "content_type": self.headers.get("Content-Type"), "body": body}) + "\n")
        data = json.dumps(payload).encode()
        route = self.path.split("?", 1)[0]
        if self.command == "POST" and (("cw-slow" in body and route.endswith("/service/tickets")) or ("llm-slow" in body and route == "/api/generate")):
            time.sleep(SLOW)
        trickle = self.command == "POST" and route == "/api/generate" and "llm-trickle" in body
        try:
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            if not trickle:
                self.wfile.write(data)
                return
            for i in range(len(data)):
                time.sleep(TRICKLE / len(data))
                self.wfile.write(data[i : i + 1])
                self.wfile.flush()
        except (BrokenPipeError, ConnectionResetError):
            pass  # the client gave up (its soft time limit)

    do_GET = do_POST = do_PATCH = _handle

    def log_message(self, *args: object) -> None:
        pass


ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
