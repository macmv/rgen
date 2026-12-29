"""Run with python3 tools/climate_editor/serve.py and open the printed URL."""
import hashlib
import json
import os
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from tempfile import NamedTemporaryFile

EDITOR = Path(__file__).resolve().parent
CLIMATES = EDITOR.parents[1] / "rgen" / "climates.json"
ASSETS = {
    "/rgen/rgen-biome/biome-names.js": (EDITOR.parents[1] / "rgen/rgen-biome/biome-names.js", "text/javascript"),
    "/ecoregion.js": ("ecoregion.js", "text/javascript"),
    "/geography.js": ("geography.js", "text/javascript"),
    "/climate-mix.js": ("climate-mix.js", "text/javascript"),
    "/nouislider.min.js": ("nouislider.min.js", "text/javascript"),
    "/nouislider.min.css": ("nouislider.min.css", "text/css"),
    "/": ("index.html", "text/html"),
    "/project": ("index.html", "text/html"),
    "/editor.js": ("editor.js", "text/javascript"),
    "/editor.css": ("editor.css", "text/css"),
}

ICON_DIR = EDITOR.parents[1] / "art" / "icons" / "geography"
for icon in ICON_DIR.glob("*.png"):
    ASSETS["/art/icons/geography/" + icon.name] = (icon, "image/png")


def revision(content):
    return '"' + hashlib.sha256(content).hexdigest() + '"'


class Editor(BaseHTTPRequestHandler):
    def respond(self, status, content=b"", media="text/plain", etag=None):
        self.send_response(status)
        self.send_header("Content-Type", media + ("; charset=utf-8" if media.startswith(("text/", "application/json")) else ""))
        self.send_header("Content-Length", str(len(content)))
        self.send_header("Cache-Control", "no-store")
        if etag:
            self.send_header("ETag", etag)
        self.end_headers()
        self.wfile.write(content)

    def local_host(self):
        return self.headers.get("Host") == f"127.0.0.1:{self.server.server_port}"

    def do_GET(self):
        if not self.local_host():
            return self.respond(403)
        if self.path == "/":
            self.send_response(302)
            self.send_header("Location", "/project")
            self.end_headers()
            return
        if self.path == "/project/climates.json":
            try:
                content = CLIMATES.read_bytes()
            except OSError:
                return self.respond(500, b"Could not read rgen/climates.json.")
            return self.respond(200, content, "application/json", revision(content))
        if self.path in ASSETS:
            name, media = ASSETS[self.path]
            return self.respond(200, (EDITOR / name).read_bytes(), media)
        self.respond(404)

    def do_POST(self):
        if self.path != "/project/climates.json":
            return self.respond(404)
        if not self.local_host() or self.headers.get("Origin") != "http://" + self.headers["Host"]:
            return self.respond(403)
        if self.headers.get("Content-Type") != "application/json":
            return self.respond(415)
        try:
            size = int(self.headers.get("Content-Length", ""))
            if not 0 < size <= 16 * 1024 * 1024:
                return self.respond(413)
            content = self.rfile.read(size)
            document = json.loads(content)
            if not isinstance(document, list) or not {"climate_table", "climates", "ecoregions"} <= {
                s.get("type") for s in document if isinstance(s, dict)
            }:
                return self.respond(400, b"Expected a climate document.")
        except (ValueError, TypeError):
            return self.respond(400, b"Invalid climate JSON.")
        temp = None
        try:
            if self.headers.get("If-Match") != revision(CLIMATES.read_bytes()):
                return self.respond(409, b"The project file changed on disk. Reopen it before submitting.")
            with NamedTemporaryFile(dir=CLIMATES.parent, delete=False) as out:
                temp = Path(out.name)
                out.write(content)
            temp.chmod(CLIMATES.stat().st_mode & 0o777)
            os.replace(temp, CLIMATES)
        except OSError:
            return self.respond(500, b"Could not write rgen/climates.json.")
        finally:
            if temp:
                temp.unlink(missing_ok=True)
        self.respond(200, etag=revision(content))


if __name__ == "__main__":
    with HTTPServer(("127.0.0.1", 8765), Editor) as server:
        print("Rgen Local Climate Editor: http://127.0.0.1:8765/project", flush=True)
        server.serve_forever()
