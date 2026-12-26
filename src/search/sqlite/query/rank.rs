use super::super::tokenizer::Tokenizer;
use super::*;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use std::cell::RefCell;

const FUSION_WORDS: usize = 128;
const FUSION_VECTORS: usize = 100;
// The shipped potion-base-8m model scores unrelated ledger passages below 0.30
// in the relevance corpus. Keep this floor independent of lexical overlap.
const SEMANTIC_FLOOR: f32 = 0.30;
const WORD_WEIGHT: f32 = 0.04;

type Identity = (String, String, String, String, usize);
struct Candidate {
    passage: i64,
    source: i64,
    key: Identity,
    score: f32,
    segment: Option<Range<usize>>,
    word: bool,
}
impl Candidate {
    fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        let quality = -r.get::<_, f32>(7)?;
        Ok(Self {
            passage: r.get(0)?,
            source: r.get(1)?,
            key: (r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?),
            score: WORD_WEIGHT * quality / (1. + quality),
            segment: None,
            word: true,
        })
    }
}

struct Terms<'a> {
    tokenizer: Tokenizer<'a>,
    sequence: Vec<String>,
    words: HashSet<String>,
    fts: String,
}
impl<'a> Terms<'a> {
    fn new(db: &'a Connection, query: &str) -> Result<Self> {
        let tokenizer = Tokenizer::new(db)?;
        let mut sequence = Vec::new();
        tokenizer.scan(query, |word, _, _| sequence.push(word.to_owned()))?;
        ensure!(
            !sequence.is_empty(),
            "invalid_argument: search requires a searchable word, use exact for literal text"
        );
        let words: HashSet<_> = sequence.iter().cloned().collect();
        let mut escaped = words
            .iter()
            .map(|word| format!("\"{word}\""))
            .collect::<Vec<_>>();
        escaped.sort();
        Ok(Self {
            tokenizer,
            sequence,
            words,
            fts: escaped.join(" OR "),
        })
    }

    fn page(&self, db: &Connection, q: &SearchQuery, limit: usize) -> Result<Vec<Candidate>> {
        // Compute tiers on postings before LIMIT. Only expand the selected page.
        let mut tier = String::new();
        if q.mode == SearchMode::Ranked {
            tier.push_str("CASE WHEN s.id IN whole_fields THEN 0 ");
            if self.sequence.len() > 1 {
                tier.push_str(
                    "WHEN p.id IN (SELECT rowid FROM words WHERE words MATCH ?3) THEN 1 ",
                );
                if self.words.len() > 1 {
                    tier.push_str(
                        "WHEN p.id IN (SELECT rowid FROM words WHERE words MATCH ?4) THEN 2 ",
                    );
                }
            }
            tier.push_str("ELSE 3 END,");
        }
        let sql=format!("SELECT p.id,p.source_id,s.project,s.family,s.source_key,s.part,p.start_byte,bm25(words)
            FROM words CROSS JOIN passages p ON p.id=words.rowid JOIN eligible s ON s.id=p.source_id
            {metadata} WHERE words MATCH ?1
            ORDER BY {tier} bm25(words),s.project,s.family,s.source_key,s.part,p.start_byte LIMIT ?5",
            metadata=if tier.is_empty(){""}else{"JOIN search_parts m ON m.source_id=s.id"});
        let mut statement = db.prepare(&sql)?;
        Ok(statement
            .query_map(
                params![
                    self.fts,
                    q.text,
                    format!("\"{}\"", self.sequence.join(" ")),
                    self.fts.replace(" OR ", " AND "),
                    limit
                ],
                Candidate::row,
            )?
            .collect::<rusqlite::Result<_>>()?)
    }

    fn locate(&self, text: &str) -> Result<Range<usize>> {
        // A later phrase takes precedence over an isolated first match.
        let mut phrase = None;
        let mut first = None;
        let mut window = std::collections::VecDeque::new();
        self.tokenizer.scan(text, |token, start, end| {
            if phrase.is_some() {
                return;
            }
            if let Some(word) = self.words.get(token) {
                first.get_or_insert(start..end);
                window.push_back((word, start));
                if window.len() > self.sequence.len() {
                    window.pop_front();
                }
                if window.iter().map(|(word, _)| *word).eq(&self.sequence) {
                    phrase = Some(window[0].1..end);
                }
            } else {
                window.clear();
            }
        })?;
        phrase
            .or(first)
            .context("missing lexical match in indexed passage")
    }
}

fn vector_candidates(
    db: &Connection,
    engine: &super::super::semantic::Engine,
    text: &str,
) -> Result<Vec<Candidate>> {
    let small = db
        .prepare("SELECT e.id FROM eligible s JOIN embeddings e ON e.source_id=s.id LIMIT 4097")?
        .query_map([], |r| r.get::<_, u64>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let scope=RefCell::new(db.prepare("SELECT EXISTS(SELECT 1 FROM embeddings e JOIN eligible s ON s.id=e.source_id WHERE e.id=?)")?);
    let failure = RefCell::new(None);
    let result = engine.matches(text, &small, FUSION_VECTORS, |id| {
        match scope.borrow_mut().query_row([id], |r| r.get::<_, bool>(0)) {
            Ok(found) => found,
            Err(error) => {
                *failure.borrow_mut() = Some(error);
                false
            }
        }
    })?;
    if let Some(error) = failure.into_inner() {
        return Err(error.into());
    }

    let mut locate = db.prepare(
        "SELECT p.id,p.source_id,s.project,s.family,s.source_key,s.part,p.start_byte,0,e.start_byte,e.end_byte
         FROM embeddings e JOIN eligible s ON s.id=e.source_id JOIN passages p ON p.source_id=s.id
         WHERE e.id=? AND p.start_byte<=e.start_byte AND (s.state='ready' OR e.start_byte<s.indexed_bytes)
         ORDER BY p.start_byte DESC LIMIT 1")?;
    let mut candidates = Vec::new();
    for (id, score) in result {
        if score < SEMANTIC_FLOOR {
            continue;
        }
        if let Some(item) = locate
            .query_row([id], |r| {
                let mut c = Candidate::row(r)?;
                c.score = score;
                c.segment = Some(r.get(8)?..r.get(9)?);
                c.word = false;
                Ok(c)
            })
            .optional()?
        {
            candidates.push(item);
        }
    }
    Ok(candidates)
}

fn fuse(
    db: &Connection,
    terms: &Terms<'_>,
    mut words: Vec<Candidate>,
    mut vectors: Vec<Candidate>,
) -> Result<Vec<Candidate>> {
    let mut lexical =
        db.prepare("SELECT EXISTS(SELECT 1 FROM words WHERE rowid=?1 AND words MATCH ?2)")?;
    vectors.sort_by(|a, b| {
        b.score.total_cmp(&a.score).then_with(|| {
            a.segment
                .as_ref()
                .unwrap()
                .start
                .cmp(&b.segment.as_ref().unwrap().start)
        })
    });
    let mut tail = words.split_off(words.len().min(FUSION_WORDS));
    let mut emitted = HashSet::new();
    for mut v in vectors {
        if !emitted.insert(v.passage) {
            continue;
        }
        if let Some(w) = words.iter_mut().find(|w| w.passage == v.passage) {
            w.score += v.score;
            w.segment = v.segment;
        } else {
            // The lexical tail may not have been fetched yet. Its hits keep the vector score.
            v.word = lexical.query_row(params![v.passage, terms.fts], |row| row.get(0))?;
            words.push(v);
        }
    }
    words.sort_unstable_by(|a, b| b.score.total_cmp(&a.score).then(a.key.cmp(&b.key)));
    words.extend(tail.drain(..).filter(|w| !emitted.contains(&w.passage)));
    Ok(words)
}

fn hits(
    db: &Connection,
    reader: &mut Reader<'_>,
    q: &SearchQuery,
    terms: &Terms<'_>,
    page: &[Candidate],
) -> Result<Vec<Hit>> {
    if page.is_empty() {
        return Ok(Vec::new());
    }

    let mut bounds=db.prepare("SELECT coalesce((SELECT min(start_byte) FROM passages WHERE source_id=?1 AND start_byte>?2),
                (SELECT indexed_bytes FROM sources WHERE id=?1 AND state='indexing_text'),?3)")?;
    // Traverse each source once, writing excerpts back at their ranked positions.
    let mut order = page.iter().enumerate().collect::<Vec<_>>();
    order.sort_unstable_by_key(|(_, row)| (row.source, row.key.4));
    let mut items = (0..page.len()).map(|_| None).collect::<Vec<_>>();
    for group in order.chunk_by(|(_, a), (_, b)| a.source == b.source) {
        let indexed = Indexed::load(db, group[0].1.source)?;
        let (source, bytes) = match Source::read(db, reader, &indexed) {
            Ok(pair) => pair,
            Err(e) if e.is::<crate::search::StaleSource>() => {
                reader.stale.insert(indexed.project);
                continue;
            }
            Err(e) => return Err(e),
        };
        let text = bytes.as_ref();
        {
            let mut line = 1;
            let mut counted_to = 0;
            for &(rank, candidate) in group {
                let (span, via) = if candidate.word {
                    let start = candidate.key.4;
                    let end = bounds.query_row(params![source.id, start, text.len()], |r| {
                        r.get::<_, usize>(0)
                    })?;
                    let local = terms.locate(&text[start..end])?;
                    let via: &[&str] = if candidate.segment.is_some() {
                        &["words", "semantic"]
                    } else {
                        &["words"]
                    };
                    (start + local.start..start + local.end, via)
                } else {
                    (candidate.segment.clone().unwrap(), &["semantic"][..])
                };
                line += text.as_bytes()[counted_to..span.start]
                    .iter()
                    .filter(|&&b| b == b'\n')
                    .count();
                counted_to = span.start;
                items[rank] = Some(source.hit(q, text, span, line, candidate.score, via));
            }
        }
    }
    Ok(items.into_iter().flatten().collect())
}

fn prefix(items: &[Candidate]) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for item in items {
        hash.update(item.passage.to_le_bytes());
    }
    URL_SAFE_NO_PAD.encode(hash.finalize())
}

pub(super) fn ranked(
    db: &Connection,
    reader: &mut Reader<'_>,
    q: &SearchQuery,
    c: &Cursor,
    limit: usize,
    engine: Option<&super::super::semantic::Engine>,
) -> Result<(Vec<Hit>, Option<Cursor>, usize)> {
    let terms = Terms::new(db, &q.text)?;
    if q.mode == SearchMode::Ranked {
        db.execute_batch("CREATE TEMP TABLE IF NOT EXISTS whole_fields(id INTEGER PRIMARY KEY); DELETE FROM whole_fields;")?;
        let mut stmt = db.prepare("SELECT s.id FROM eligible s JOIN search_parts m ON m.source_id=s.id
            WHERE s.disk_path='' AND s.byte_len=? AND s.digest=? AND m.field IN ('id','title','question','name','tag')")?;
        let mut matches = stmt.query(params![q.text.len(), crate::records::digest(&q.text)])?;
        while let Some(r) = matches.next()? {
            let row = Indexed::load(db, r.get(0)?)?;
            let text = match reader.text(&row) {
                Ok(text) => text,
                Err(e) if e.is::<crate::search::StaleSource>() => {
                    reader.stale.insert(row.project);
                    continue;
                }
                Err(e) => return Err(e),
            };
            if text == q.text {
                db.execute("INSERT INTO whole_fields VALUES(?)", [row.id])?;
            }
        }
    }
    let count = if q.verbose {
        db.query_row("SELECT count(*) FROM words CROSS JOIN passages p ON p.id=words.rowid JOIN eligible s ON s.id=p.source_id WHERE words MATCH ?",[&terms.fts],|r|r.get(0))?
    } else {
        0
    };
    let size = c
        .offset
        .checked_add(limit + 1)
        .context("invalid_argument: invalid search cursor")?;
    let rows = if let Some(engine) = engine {
        let lexical = terms.page(db, q, size.max(FUSION_WORDS))?;
        fuse(db, &terms, lexical, vector_candidates(db, engine, &q.text)?)?
    } else {
        terms.page(db, q, size)?
    };
    ensure!(
        c.offset <= rows.len() && (c.offset == 0 || c.prefix == prefix(&rows[..c.offset])),
        "cursor_stale: search result order changed"
    );
    let end = (size - 1).min(rows.len());
    let items = hits(db, reader, q, &terms, &rows[c.offset..end])?;
    let next = (end < rows.len()).then(|| Cursor {
        offset: end,
        prefix: prefix(&rows[..end]),
        ..c.clone()
    });
    Ok((items, next, count))
}

#[test]
fn vector_beyond_lexical_head_keeps_its_match_on_every_page() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(
        "CREATE VIRTUAL TABLE words USING fts5(text,content='',tokenize='unicode61');
        INSERT INTO words(rowid,text) VALUES (129,'manifest unrelated'),(130,'unrelated');",
    )?;
    let terms = Terms::new(&db, "manifest")?;
    for size in [128, 129, 131] {
        let candidate = |passage, score, segment: Option<Range<usize>>| Candidate {
            passage,
            source: passage,
            key: (
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                0,
            ),
            score,
            word: segment.is_none(),
            segment,
        };
        let words = (1..=size)
            .filter(|id| *id != 130)
            .map(|id| candidate(id, 0.01, None))
            .collect();
        let hits = fuse(
            &db,
            &terms,
            words,
            vec![
                candidate(129, 0.4, Some(1..3)),
                candidate(129, 0.8, Some(2..4)),
                candidate(130, 0.6, Some(0..3)),
                candidate(1, 0.5, Some(0..3)),
            ],
        )?;
        assert_eq!(hits.len(), if size == 131 { 131 } else { 130 });
        if size == 131 {
            assert_eq!(hits.last().unwrap().passage, 131);
        }
        assert_eq!(hits[0].segment, Some(2..4));
        assert!(hits[2].word && hits[2].segment.is_some());
        assert_eq!(hits[0].passage, 129);
        assert!(
            hits[0].word,
            "lexical passage beyond #128 lost its highlights"
        );
        assert_eq!(hits[0].score, 0.8);
        assert!(!hits[1].word);
        assert_eq!(terms.locate("manifest unrelated")?, 0..8);
    }
    Ok(())
}
