CREATE TABLE semantic_jobs(
 source_id INTEGER PRIMARY KEY REFERENCES sources(id) ON DELETE CASCADE,
 next_byte INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE embeddings(
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
 start_byte INTEGER NOT NULL, end_byte INTEGER NOT NULL, vector BLOB NOT NULL,
 UNIQUE(source_id,start_byte)
);
CREATE TABLE removed_embeddings(id INTEGER PRIMARY KEY);
CREATE TRIGGER embedding_removed AFTER DELETE ON embeddings BEGIN
 INSERT OR IGNORE INTO removed_embeddings VALUES(OLD.id);
END;
CREATE VIEW semantic_sources AS
 SELECT id FROM sources WHERE state IN ('ready','indexing_text') AND byte_len>0;
CREATE TABLE embedding_model(id TEXT PRIMARY KEY);
CREATE TRIGGER vector_added AFTER INSERT ON embeddings BEGIN
 INSERT INTO query_versions(project,vectors) SELECT project,1 FROM sources WHERE id=NEW.source_id
 ON CONFLICT(project) DO UPDATE SET vectors=vectors+1;
END;

CREATE TABLE graph_checkpoint(singleton INTEGER PRIMARY KEY CHECK(singleton=1),last_id INTEGER NOT NULL,digest TEXT NOT NULL);
