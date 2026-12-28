Usage: ori project import SNAPSHOT [--project PATH] [--port PORT] [--json]

Import a static snapshot into an empty registered project. Only the CLI offers
this command. Both paths resolve from the working directory. Ori reads the
directory through the selected local daemon. Register the project first.
Importing identical bytes again returns the original counts and SHA-256.
A different snapshot requires a pristine destination.

Version 1 consists of snapshot.jsonl and optional evidence under files/.
Use UTF-8, one JSON object per line, starting with {"version":1}. Include at
least one entry or artifact. Convert other formats yourself. Markdown files
can be attached as opaque evidence. A native database needs backup restore.

Each subsequent line has a record field. Required fields follow each name.
Fields in brackets are optional. Every local id is a unique nonblank string.
Omit parent on roots. List parents before children. Other references can
point forward. Ori assigns public IDs using the project key and entry order.

entry     id type title status author [parent desc requirements tags archived
          disposition decision finding history]
artifact  id name path size sha256 author [owner]
note      owner text recorded_at author
log       owner text author [recorded_at artifact]
flow      owner state [checkpoint next wait outcome]
budget    owner initial used [cap deadline]
pass      owner round key assignment [outcome]

Entry types are task, milestone, pull_request, sub_task, decision, defect
and backlog_item. Status is planned, in-progress, blocked, paused or closed.
Requirements are strings in an array. Optional tags are an array of strings,
for example "tags":["api","release-2"]. Ori trims and lowercases each tag,
then sorts and deduplicates them. Use at most 16 distinct tags, each 1–48
ASCII letters, digits, dots, underscores or hyphens, starting with a letter
or digit. Omit the # prefix.

Use {"kind":"owner"} or
{"kind":"agent","agent":"name","session":"id"} for author. Agent and
session must both be nonblank. Event times are RFC3339 instants with at most
nine fractional digits. Log records require a top-level entry of type task and can
use YYYY-MM-DD or omit recorded_at. Date-only logs sort at UTC midnight,
undated logs last.

Only roots can set archived. An archived root must be a closed entry of
type task with disposition completed, cancelled or superseded. Descendants
inherit the archive flag. Only completed requires every descendant to be
closed. Restoring an archived branch leaves the root closed until its
status changes. Other closed entries can specify completed or rejected.

History is optional. If supplied, it is a nonempty array of {status,
recorded_at, author, [reason]} in nondecreasing time order with distinct
adjacent statuses, ending at the current status. Decision entries require
decision with options (an ordered string array, empty for free response).
A closed decision includes
answer inside decision with value (text or a one-based option number), author,
recorded_at and optional reason. Its final history row must match the answer
time and author. Its reason must match if supplied and otherwise inherits the
answer reason.

Defects and backlog items require finding with kind defect or
proposal/improvement respectively. Optional finding fields are status
(Open or Closed), blocking (boolean), severity (low, medium, high or
critical), evidence (text), affected (entry id) and artifact (artifact id).

Every regular evidence file needs a relative path under files/, its size
in bytes and its lowercase SHA-256. Links and unlisted files are rejected.
Omit owner for project evidence. For one owner and name, revisions follow
file order. Logs and findings pin an exact artifact id.

A flow belongs to one entry. Its state is running, paused, waiting (requires
wait with reason and optional key) or closed (requires outcome). Checkpoint
and next are strings. A top-level budget has nonnegative integer totals,
optional cap and optional deadline in UTC as YYYY-MM-DDTHH:MM:SSZ.
Passes identify their flow owner. Assign
each round from initial + 1 through used once per budget, with unique keys.
An unfinished pass omits outcome. Archived branches need closed flows and
finished passes.

Errors

- invalid_argument indicates an invalid snapshot. Check the reported line
  and field, IDs, source paths, sizes and hashes. Remove extra fields.
- unregistered_project requires project add on the selected daemon.
- conflict means the project has data or the source or destination changed.
  Check both before retrying. Use a fresh destination for different data.
- integrity_error indicates damaged managed bytes. Restore them from backup.

Example for a new project with a separate snapshot directory

```bash
set -eo pipefail
mkdir -p ../snapshot/files
printf 'abc' | tee ../snapshot/files/proof.txt
printf '%s\n' '{"version":1}' \
  '{"record":"entry","author":{"kind":"owner"},"id":"build","type":"task","title":"Verify build","status":"planned"}' \
  '{"record":"artifact","author":{"kind":"owner"},"id":"proof","owner":"build","name":"report","path":"files/proof.txt","size":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}' \
  '{"record":"log","author":{"kind":"owner"},"owner":"build","recorded_at":"2026-12-16T10:00:00Z","text":"Report received","artifact":"proof"}' |
  tee ../snapshot/snapshot.jsonl
ori project add . --key QA
ori project import ../snapshot
ori task show QA-T-1
ori artifact show report --task QA-T-1
ori timeline --event log
```
