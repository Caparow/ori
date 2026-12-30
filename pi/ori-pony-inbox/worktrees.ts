import { execFileSync } from "node:child_process";
import { closeSync, constants, lstatSync, openSync, readdirSync, readSync, realpathSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, resolve, sep } from "node:path";

function bare(common: string) {
  const env = { ...process.env };
  for (const key of Object.keys(env)) if (key.startsWith("GIT_")) delete env[key];
  return execFileSync("git", ["--git-dir=" + common, "config", "--local", "--bool", "--get", "core.bare"], {
    env, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"],
  }) === "true\n";
}

const MAX_GITFILE_BYTES = 1 << 20;
const GITDIR = "gitdir: ";

function pointer(path: string) {
  const info = lstatSync(path, { throwIfNoEntry: false });
  if (!info?.isFile() || !info.size || info.size > MAX_GITFILE_BYTES) return;
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const bytes = Buffer.alloc(info.size + 1);
    if (readSync(fd, bytes) !== info.size) return;
    const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
    const line = decoder.decode(bytes.subarray(0, info.size)).replace(/\n$/, "");
    if (!/[\r\n\0]/.test(line)) return line;
  } finally {
    closeSync(fd);
  }
}

// Git's worktree list can silently omit entries with missing or unreadable backlinks.
function linked(common: string) {
  const dir = join(common, "worktrees");
  const info = lstatSync(dir, { throwIfNoEntry: false });
  if (!info) return [];
  if (!info.isDirectory()) throw new Error("Invalid Git worktrees directory: " + dir);
  return readdirSync(dir, { withFileTypes: true }).map(entry => {
    const metadata = join(dir, entry.name);
    if (!entry.isDirectory()) throw new Error("Invalid Git worktree entry: " + metadata);
    const backlink = pointer(join(metadata, "gitdir"));
    if (!backlink?.endsWith(sep + ".git")) throw new Error("Invalid Git worktree backlink: " + metadata);
    return { root: dirname(resolve(metadata, backlink)), metadata };
  });
}

export function contains(root: string, path: string) {
  return root === path || path.startsWith(join(root, sep));
}

export function worktrees(project: string, common: string) {
  const marker = join(project, ".git");
  const info = lstatSync(marker, { throwIfNoEntry: false });
  if (common === project && !info) {
    // A linked checkout can still resolve this common directory when the bare HEAD is missing.
    if (!["objects", "refs"].every(name => statSync(join(common, name), { throwIfNoEntry: false })?.isDirectory()))
      return { project, common, roots: [], verify() {} };
    const head = join(common, "HEAD");
    if (!lstatSync(head, { throwIfNoEntry: false })) throw new Error("Missing Git HEAD: " + head);
  }
  // A separate Git directory can itself be named .git, without a checkout in its parent.
  const links = linked(common);
  function verify(denied: readonly string[]) {
    if (common === project ? !bare(common) : common !== marker || !info?.isDirectory())
      throw new Error(`Cannot identify the main checkout for ${project} using ${common}`);
    for (const { root, metadata } of links) {
      const file = join(metadata, "commondir");
      const target = pointer(file);
      if (!target || realpathSync.native(isAbsolute(target) ? target : metadata + sep + target) !== common)
        throw new Error(`Expected ${file} to point to ${common}`);
      if (denied.some(path => contains(path, root))) throw new Error("Inaccessible Git worktree: " + root);
      if (!lstatSync(root, { throwIfNoEntry: false })?.isDirectory())
        throw new Error("Missing or invalid Git worktree: " + root);
      // After a manual move, the old checkout path may belong to another repository.
      const checkout = join(root, ".git");
      const link = pointer(checkout);
      if (!link?.startsWith(GITDIR) || resolve(root, link.slice(GITDIR.length)) !== metadata)
        throw new Error(`Expected ${checkout} to point back to ${metadata}`);
    }
  }
  return { project, common, roots: [project, common, ...links.map(link => link.root)], verify };
}
