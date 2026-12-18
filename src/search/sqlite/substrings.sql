CREATE TABLE substring_chunks(
 id INTEGER PRIMARY KEY, source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
 start_byte INTEGER NOT NULL, UNIQUE(source_id,start_byte)
);
CREATE VIRTUAL TABLE substrings USING fts5(text,content='',contentless_delete=1,tokenize='trigram case_sensitive 1');
CREATE TABLE substring_jobs(source_id INTEGER PRIMARY KEY REFERENCES sources(id) ON DELETE CASCADE,next_byte INTEGER NOT NULL DEFAULT 0);
CREATE TRIGGER substring_chunk_removed BEFORE DELETE ON substring_chunks BEGIN
 DELETE FROM substrings WHERE rowid=OLD.id;
END;
