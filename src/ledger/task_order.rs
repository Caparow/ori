/// A fixed-width distance from SQLite's last supported instant sorts newest first.
/// Unknown times follow known times.
macro_rules! newest_first {
    ($time:literal) => {
        concat!(
            "COALESCE(ROUND((julianday('9999-12-31T23:59:59.999Z') - julianday(",
            $time,
            ")) * 86400000), 999999999999999)"
        )
    };
}
pub(super) use newest_first;

// '!' sorts before every allowed label character.
pub(super) const ROOTS: &str = concat!(
    "
    ordered_roots(id,sort_key,status) AS (
        SELECT n.id, printf('%d:%015d:%s!%s/',
            CASE WHEN n.kind <> 'task' THEN 6 ELSE CASE n.current_status
                WHEN 'in-progress' THEN 0 WHEN 'blocked' THEN 1 WHEN 'paused' THEN 2
                WHEN 'planned' THEN 3 WHEN 'closed' THEN CASE
                    WHEN json_extract(n.data,'$.disposition')='rejected' THEN 5 ELSE 4 END END END,
            CASE WHEN n.kind = 'task' THEN ",
    newest_first!("h.recorded_at"),
    " ELSE 0 END,
            n.label,n.kind),n.current_status
        FROM work_nodes n
        JOIN entry_status_history h ON h.id=(
            SELECT id FROM entry_status_history WHERE entry_id=n.id ORDER BY id DESC LIMIT 1)
        WHERE n.parent=0)"
);

pub(super) fn projection(scoped: bool, direct: bool) -> String {
    let seed = if scoped {
        "SELECT ?1,'0/',1"
    } else {
        "SELECT id,sort_key,0 FROM ordered_roots"
    };
    // Direct rows need their first retained children through any intervening decisions.
    let expand = if direct {
        " WHERE w.first_level OR w.kind='decision'"
    } else {
        ""
    };
    format!(
        ", seed(id,sort,boundary) AS ({seed}),
    walk(id,sort,kind,pp,first_level,boundary) AS (
        SELECT n.id,s.sort,n.kind,NULL,1,s.boundary
        FROM seed s JOIN work_nodes n ON n.id=s.id
        UNION ALL
        SELECT c.id,w.sort||printf('%020d:%020d/',c.ordinal,c.id),c.kind,
            CASE WHEN w.kind='decision' THEN w.pp ELSE w.id END,
            w.boundary OR (w.first_level AND w.kind='decision'),0
        FROM walk w JOIN work_nodes c ON c.parent=w.id{expand}
    ),
    retained AS MATERIALIZED (SELECT * FROM walk WHERE kind<>'decision'),
    projected AS (
        SELECT r.*,r.id IN (SELECT DISTINCT pp FROM retained WHERE pp IS NOT NULL) AS has_children FROM retained r
    )"
    )
}
