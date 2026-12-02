"""A small Flask service with one route whose path is built at run time."""
import os

from flask import Flask, jsonify

app = Flask(__name__)
PREFIX = os.environ.get("API_PREFIX", "")


@app.route("/")
def index():
    return jsonify(ok=True)


@app.route("/users", methods=["GET", "POST"])
def users():
    return jsonify([])


@app.get("/users/<int:user_id>")
def user(user_id):
    return jsonify(id=user_id)


@app.delete("/items/<name>")
def drop_item(name):
    return jsonify(name=name)


@app.route(PREFIX + "/dynamic")
def dynamic():
    return jsonify(dynamic=True)


if __name__ == "__main__":
    app.run(port=int(os.environ["PORT"]))
