"""Deterministic ConnectWise/Ollama stand-in for worker-check.sh: answers by path and query,
appends every request (method, path with query, body) to the log file given as argv[2]."""

import json
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer
from urllib.parse import unquote_plus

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
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    do_GET = do_POST = do_PATCH = _handle

    def log_message(self, *args: object) -> None:
        pass


HTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
