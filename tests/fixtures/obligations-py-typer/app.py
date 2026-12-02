"""A typer application with a callback and a sub-application."""
from typing import Annotated

import typer

app = typer.Typer()
users = typer.Typer()
app.add_typer(users, name="users")


@app.callback()
def main(verbose: bool = False):
    typer.echo(verbose)


@app.command()
def hello(name: str, shout: Annotated[bool, typer.Option("--shout/--quiet")] = False):
    typer.echo(name.upper() if shout else name)


@users.command("add")
def add_user(name: str, admin: bool = False):
    typer.echo(f"{name} {admin}")


if __name__ == "__main__":
    app()
