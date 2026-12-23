// The database of the server that a run starts.
//
// Each run creates a database of its own, which the server migrates on start, and drops it when the
// run ends, also after failed tests, a server that does not start, or Ctrl+C. Runs in several
// worktrees with different migrations then never share a schema, and the development database is
// never touched. As with the ports in `addresses.ts`, the first process that loads this module
// creates the database and puts its address into its environment; the workers inherit it. That
// happens for every run that does not test a running server (`FERRIX_TEST_SERVER`), also one that
// only lists the tests or only tests the design book.
//
// The database lives on the PostgreSQL that `FERRIX_TEST_DATABASE_URL` points to, as for the Rust
// tests, by default the one from `compose.yaml`. Creating and dropping it needs `sqlx-cli`, as
// described under "Database queries" in `README.md`.

import { spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { constants } from "node:os";

import { GIVEN_SERVER } from "./addresses.ts";

// The address of the run's database. The run sets it itself; it is not meant to be set by hand.
const RUN_VARIABLE = "FERRIX_TEST_RUN_DATABASE_URL";
// The database from `compose.yaml`, as in `crates/ferrix-db/src/test_database.rs`.
const DEFAULT_SERVER_URL = "postgres://ferrix:ferrix@127.0.0.1:5432/ferrix";

/** Runs `cargo sqlx database <arguments>` against the database at `url`. */
function sqlx(url: string, ...arguments_: string[]): void {
  const result = spawnSync("cargo", ["sqlx", "database", ...arguments_, "--no-dotenv", "--database-url", url], {
    stdio: ["ignore", "ignore", "pipe"],
    encoding: "utf8",
  });
  if (result.error !== undefined) {
    throw new Error(`cannot run cargo sqlx: ${result.error.message}`);
  }
  if (result.status !== 0) {
    throw new Error(`cargo sqlx database ${arguments_.join(" ")} failed: ${result.stderr.trim()}`);
  }
}

/** Drops the database at `url`, and reports on standard error if that fails. */
function drop(url: string, name: string): void {
  try {
    sqlx(url, "drop", "-y", "--force");
  } catch (error) {
    console.error(`cannot drop the database of this run, ${name}: ${String(error)}`);
  }
}

/** Creates a database with a name of its own, drops it when this process exits, and returns its address. */
function create(): string {
  const url = new URL(process.env.FERRIX_TEST_DATABASE_URL || DEFAULT_SERVER_URL);
  const name = `ferrix_browser_${randomUUID().replaceAll("-", "")}`;
  url.pathname = `/${name}`;
  // A `dbname` in the address wins over the path, in sqlx-cli and in the server alike.
  url.searchParams.set("dbname", name);
  const address = url.toString();
  // sqlx-cli has no option for the template, so PostgreSQL copies `template1`, unlike the Rust tests
  // with `template0`. Creating fails while another session is connected to `template1`.
  sqlx(address, "create");
  // Only synchronous work runs on `exit`. `--force` disconnects a server that is still running.
  process.on("exit", () => drop(address, name));
  // Playwright ends the run on Ctrl+C, but other signals, such as from `timeout` or a closed terminal,
  // would end the process without `exit`. They end the run as Ctrl+C does instead, or, before
  // Playwright handles Ctrl+C, end the process after dropping the database.
  for (const signal of ["SIGTERM", "SIGHUP"] as const) {
    process.on(signal, () => {
      if (process.listenerCount("SIGINT") > 0) {
        process.kill(process.pid, "SIGINT");
      } else {
        process.exit(128 + constants.signals[signal]);
      }
    });
  }
  return address;
}

/** The address of the run's database, or `undefined` if the tests use a server that is already running. */
export const DATABASE_URL = GIVEN_SERVER ? undefined : (process.env[RUN_VARIABLE] ||= create());
