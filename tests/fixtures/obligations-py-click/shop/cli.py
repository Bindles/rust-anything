"""A click group with a nested group."""
import click


@click.group()
@click.option("--debug/--no-debug", default=False)
def cli(debug):
    click.echo(debug)


@cli.command()
@click.option("--port", "-p", default=8000, envvar="SHOP_PORT")
def serve_now(port):
    click.echo(port)


@cli.command("import")
@click.argument("path")
@click.option("--dry-run", is_flag=True)
def import_(path, dry_run):
    click.echo(path)


@cli.group()
def db():
    pass


@db.command()
@click.option("--steps", type=int)
def migrate(steps):
    click.echo(steps)


if __name__ == "__main__":
    cli()
