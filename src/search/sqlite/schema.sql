PRAGMA journal_mode=WAL;
PRAGMA synchronous=FULL;
PRAGMA foreign_keys=ON;
CREATE TABLE projects(
 project TEXT PRIMARY KEY, epoch TEXT NOT NULL DEFAULT '', generation INTEGER NOT NULL DEFAULT 0,
 stamp TEXT NOT NULL DEFAULT '', family INTEGER NOT NULL DEFAULT 0, scan_row INTEGER NOT NULL DEFAULT 0,
 seq INTEGER NOT NULL DEFAULT 0, target INTEGER NOT NULL DEFAULT 0, state TEXT NOT NULL DEFAULT 'pending', error TEXT);
CREATE TABLE entries(project TEXT NOT NULL REFERENCES projects ON DELETE CASCADE,
 owner INTEGER NOT NULL, parent INTEGER NOT NULL, kind TEXT NOT NULL,
 closed INTEGER NOT NULL, PRIMARY KEY(project,owner));
CREATE TABLE entry_details(project TEXT NOT NULL, owner INTEGER NOT NULL, status TEXT NOT NULL,
 PRIMARY KEY(project,owner), FOREIGN KEY(project,owner) REFERENCES entries(project,owner) ON DELETE CASCADE);
CREATE INDEX entry_children ON entries(project,parent);
CREATE TABLE sources(
 id INTEGER PRIMARY KEY AUTOINCREMENT, project TEXT NOT NULL REFERENCES projects ON DELETE CASCADE,
 family TEXT NOT NULL, source_key TEXT NOT NULL, part TEXT NOT NULL, owner INTEGER NOT NULL,
 kind TEXT NOT NULL, revision TEXT NOT NULL,
 byte_len INTEGER NOT NULL DEFAULT 0, snapshot_stamp TEXT NOT NULL DEFAULT '', digest TEXT NOT NULL DEFAULT '', state TEXT NOT NULL, pages TEXT NOT NULL DEFAULT '[]',
 spool TEXT NOT NULL DEFAULT '', indexed_bytes INTEGER NOT NULL DEFAULT 0, disk_path TEXT NOT NULL DEFAULT '', expected_hash TEXT NOT NULL DEFAULT '',
 fingerprint TEXT NOT NULL DEFAULT '', next_check INTEGER NOT NULL DEFAULT 0,
 UNIQUE(project,family,source_key,part));
CREATE TABLE log_blocks(
 source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
 start_byte INTEGER NOT NULL, digest TEXT NOT NULL, PRIMARY KEY(source_id,start_byte)) WITHOUT ROWID;
CREATE TABLE source_fields(source_id INTEGER PRIMARY KEY REFERENCES sources(id) ON DELETE CASCADE,
 fields TEXT NOT NULL);
CREATE INDEX source_equality ON sources(byte_len,digest) WHERE disk_path='';
CREATE INDEX source_owner ON sources(project,owner);
CREATE INDEX source_segments_pending ON sources(indexed_bytes,id) WHERE state='indexing_text';
CREATE INDEX source_spool ON sources(spool) WHERE spool<>'';
CREATE INDEX source_file_check ON sources(project,next_check,id) WHERE disk_path<>'';
CREATE INDEX source_alias ON sources(project,owner,disk_path) WHERE disk_path<>'';
CREATE TABLE passages(id INTEGER PRIMARY KEY,source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
 start_byte INTEGER NOT NULL, UNIQUE(source_id,start_byte));
CREATE VIRTUAL TABLE words USING fts5(text,content='',contentless_delete=1,tokenize='unicode61');
CREATE TRIGGER words_remove BEFORE DELETE ON passages BEGIN DELETE FROM words WHERE rowid=OLD.id; END;
CREATE TABLE retired_spools(name TEXT PRIMARY KEY);
CREATE TRIGGER retire_spool AFTER UPDATE OF spool ON sources WHEN OLD.spool<>'' AND OLD.spool<>NEW.spool BEGIN
 INSERT OR IGNORE INTO retired_spools VALUES(OLD.spool); END;
CREATE TRIGGER retire_deleted_spool AFTER DELETE ON sources WHEN OLD.spool<>'' BEGIN
 INSERT OR IGNORE INTO retired_spools VALUES(OLD.spool); END;
CREATE INDEX source_state ON sources(project,state);
CREATE VIEW project_coverage AS SELECT p.*,
 (SELECT count(*) FROM sources s WHERE s.project=p.project AND s.state IN ('pending','indexing_text')) AS pending_files,
 (SELECT count(*) FROM sources s WHERE s.project=p.project AND s.state NOT IN ('ready','pending','indexing_text')) AS unavailable_files,
 (p.state<>'ready' OR EXISTS(SELECT 1 FROM sources s WHERE s.project=p.project AND s.state IN ('pending','indexing_text'))) AS partial
 FROM projects p;

CREATE TABLE search_owners(
 project TEXT NOT NULL, owner INTEGER NOT NULL, archived INTEGER NOT NULL, assignee TEXT,
 blocking INTEGER, severity TEXT, finding_status TEXT,
 decision_state TEXT, flow_state TEXT NOT NULL, PRIMARY KEY(project,owner),
 FOREIGN KEY(project,owner) REFERENCES entries(project,owner) ON DELETE CASCADE);
CREATE TABLE search_owner_tags(
 project TEXT NOT NULL, owner INTEGER NOT NULL, tag TEXT NOT NULL,
 PRIMARY KEY(project,owner,tag),
 FOREIGN KEY(project,owner) REFERENCES entries(project,owner) ON DELETE CASCADE) WITHOUT ROWID;
CREATE INDEX search_owner_tags_tag ON search_owner_tags(project,tag,owner);
CREATE TRIGGER query_owner_tag_added AFTER INSERT ON search_owner_tags BEGIN
 INSERT INTO query_versions(project,exact) VALUES(NEW.project,1) ON CONFLICT(project) DO UPDATE SET exact=exact+1;
END;
CREATE TRIGGER query_owner_tag_removed AFTER DELETE ON search_owner_tags BEGIN
 INSERT INTO query_versions(project,exact) VALUES(OLD.project,1) ON CONFLICT(project) DO UPDATE SET exact=exact+1;
END;
CREATE TABLE search_parts(
 source_id INTEGER PRIMARY KEY REFERENCES sources(id) ON DELETE CASCADE,
 field TEXT NOT NULL, agent TEXT, session TEXT, history INTEGER NOT NULL,
 artifact TEXT, storage TEXT, recorded_at INTEGER);
CREATE TRIGGER query_owner_changed AFTER UPDATE ON search_owners BEGIN
 UPDATE query_versions SET exact=exact+1 WHERE project=NEW.project;
END;
CREATE TRIGGER query_part_changed AFTER UPDATE ON search_parts BEGIN
 UPDATE query_versions SET exact=exact+1 WHERE project=(SELECT project FROM sources WHERE id=NEW.source_id);
END;
CREATE TABLE query_versions(project TEXT PRIMARY KEY, exact INTEGER NOT NULL DEFAULT 0, vectors INTEGER NOT NULL DEFAULT 0);
CREATE TRIGGER query_source_added AFTER INSERT ON sources BEGIN
 INSERT INTO query_versions(project,exact) VALUES(NEW.project,1) ON CONFLICT(project) DO UPDATE SET exact=exact+1;
END;
CREATE TRIGGER query_source_changed AFTER UPDATE OF state,byte_len,spool,digest,revision,owner,indexed_bytes ON sources
WHEN OLD.state IS NOT NEW.state OR OLD.byte_len IS NOT NEW.byte_len OR OLD.spool IS NOT NEW.spool
 OR OLD.digest IS NOT NEW.digest OR OLD.revision IS NOT NEW.revision OR OLD.owner IS NOT NEW.owner
 OR OLD.indexed_bytes IS NOT NEW.indexed_bytes BEGIN
 INSERT INTO query_versions(project,exact) VALUES(NEW.project,1) ON CONFLICT(project) DO UPDATE SET exact=exact+1;
END;
CREATE TRIGGER query_source_removed AFTER DELETE ON sources BEGIN
 INSERT INTO query_versions(project,exact) VALUES(OLD.project,1) ON CONFLICT(project) DO UPDATE SET exact=exact+1;
END;
CREATE TRIGGER query_entry_changed AFTER UPDATE OF parent,kind,closed ON entries
WHEN OLD.parent IS NOT NEW.parent OR OLD.kind IS NOT NEW.kind
 OR OLD.closed IS NOT NEW.closed BEGIN
 INSERT INTO query_versions(project,exact) VALUES(NEW.project,1) ON CONFLICT(project) DO UPDATE SET exact=exact+1;
END;

CREATE TABLE cache_identity(singleton INTEGER PRIMARY KEY CHECK(singleton=1), generation TEXT NOT NULL, metadata TEXT NOT NULL);
CREATE INDEX files_pending ON sources(project,next_check,id)
WHERE disk_path<>'' AND state='pending';
CREATE INDEX files_linked ON sources(project,id)
WHERE disk_path<>'' AND state<>'pending' AND (expected_hash='' OR state IN ('missing','unreadable','integrity_error'));
CREATE INDEX files_managed ON sources(project,id)
WHERE disk_path<>'' AND expected_hash<>'' AND state NOT IN ('pending','missing','unreadable','integrity_error');
