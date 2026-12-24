import { resolve } from "node:path";
import { suggestedProject } from "ori-api";

export interface RegistrationDefault {
  path: string;
  note: string;
}

// P16: offer the nearest directory above the working directory that holds a ledger, else the working directory itself.
export function registrationDefault(directory: string, registered: readonly string[]): RegistrationDefault {
  const found = suggestedProject(directory, registered);
  if (found && "project" in found) return { path: "", note: "Already registered as " + found.project };
  return { path: found ? found.unregistered : resolve(directory), note: "" };
}
