"""Arguments read by hand and a server that answers by hand."""
import socketserver
import sys
from http.server import BaseHTTPRequestHandler


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.end_headers()


def main():
    name = sys.argv[1] if len(sys.argv) > 1 else "world"
    print(name)
    with socketserver.TCPServer(("127.0.0.1", 8000), Handler) as server:
        server.serve_forever()


if __name__ == "__main__":
    main()
