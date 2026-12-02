"""A small Flask service: two routes the README shows and one it never shows."""
import os
import sys

# Flask itself is not installed where the tests run: a stand-in with the same calls sits in
# site-packages/, the way a vendored dependency would.
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "site-packages"))

from flask import Flask, jsonify

app = Flask(__name__)


@app.get("/")
def index():
    return jsonify(ok=True)


@app.get("/hello/<name>")
def hello(name):
    return jsonify(hello=name)


@app.get("/reports/<name>")
def report(name):
    if name != "daily":
        return jsonify(error="no such report"), 404
    return jsonify(report=name, rows=3)


if __name__ == "__main__":
    app.run(port=int(os.environ["PORT"]))
