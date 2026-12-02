"""A greeting command line: one command, one option the README shows and one it never shows."""
import argparse
import sys


def build_parser():
    parser = argparse.ArgumentParser(prog="greet")
    sub = parser.add_subparsers(dest="command", required=True)
    hello = sub.add_parser("hello")
    hello.add_argument("name")
    hello.add_argument("--times", type=int, default=1)
    hello.add_argument("--shout", action="store_true")
    return parser


def main(argv=None):
    args = build_parser().parse_args(sys.argv[1:] if argv is None else argv)
    text = "Hello, %s!" % args.name
    if args.shout:
        text = text.upper()
    for _ in range(args.times):
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
