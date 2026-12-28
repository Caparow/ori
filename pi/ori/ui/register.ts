import { input, ProjectService, type Clients } from "ori-api";

export interface RegistrationDefault {
  path: string;
  note: string;
}

// P16: offer the nearest directory above the working directory that holds a ledger, else the working directory itself.
export async function registrationDefault(client: Clients, directory: string): Promise<RegistrationDefault> {
  const { root, registered } = await client.projects.projectResolveJson(input(ProjectService.methods.projectresolve.In, { directory }));
  if (registered) return { path: "", note: "Already registered as " + root };
  return { path: root ?? directory, note: "" };
}
