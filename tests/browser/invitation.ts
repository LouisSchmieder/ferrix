// Invitations for the tests, from the command line of the server that the run tests.

import { spawnSync } from "node:child_process";

import { GIVEN_SERVER, SERVER, SERVER_BINARY } from "./addresses.ts";
import { DATABASE_URL } from "./database.ts";

/** Why a test that needs an invitation cannot run: the database of a given server is unknown. */
export const NO_INVITATIONS = GIVEN_SERVER ? "FERRIX_TEST_SERVER is set, whose database is unknown" : undefined;

/** The link of a new invitation. */
export function invitationLink(): string {
  const result = spawnSync(SERVER_BINARY, ["admin", "invite"], {
    env: { ...process.env, FERRIX_DATABASE_URL: DATABASE_URL, FERRIX_PUBLIC_URL: SERVER },
    encoding: "utf8",
  });
  if (result.error !== undefined || result.status !== 0) {
    throw new Error(`cannot create an invitation: ${result.error?.message ?? result.stderr}`);
  }
  return result.stdout.trim();
}
