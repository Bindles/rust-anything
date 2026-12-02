import { Command, Option } from "commander";

const program = new Command();

program
  .name("tool")
  .option("-v, --verbose", "print more")
  .option("--no-color", "disable colours");

program
  .command("serve <dir>")
  .alias("s")
  .description("serve a directory")
  .option("-p, --port <number>", "port to listen on", process.env.PORT ?? "8080")
  .addOption(new Option("-H, --host <name>").env("TOOL_HOST"))
  .action((dir: string) => {
    console.log(dir, process.env.NODE_ENV);
  });

const build = program.command("build");
build.option("-w, --watch");
build.option("--out <dir>");

program.parse(process.argv);
