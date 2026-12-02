"""Command line of the tool: two commands and one global flag."""
import argparse
import sys

from tool.settings import load_home, load_port


def build_parser():
    parser = argparse.ArgumentParser(prog="tool")
    parser.add_argument("-v", "--verbose", action="store_true")
    sub = parser.add_subparsers(dest="command", required=True)

    serve = sub.add_parser("serve", aliases=["s"])
    serve.add_argument("-p", "--port", type=int, default=load_port())
    serve.add_argument("--host", default="127.0.0.1")

    build = sub.add_parser("build")
    build.add_argument("source")
    build.add_argument("-o", "--out", default=load_home())
    group = build.add_mutually_exclusive_group()
    group.add_argument("--fast", action="store_true")
    return parser


def main(argv=None):
    args = build_parser().parse_args(argv or sys.argv[1:])
    print(args.command)
    return 0


if __name__ == "__main__":
    sys.exit(main())
