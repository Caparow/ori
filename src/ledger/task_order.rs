// A fixed-width distance from SQLite's last supported instant sorts newest first.
// Unknown times follow known times. '!' sorts before every allowed label character.
pub(super) const ROOTS: &str = "
    ordered_roots(id,sort_key,status) AS (
        SELECT n.id, printf('%d:%015d:%s!%s/',
            CASE WHEN n.kind <> 'task' THEN 6 ELSE CASE n.current_status
                WHEN 'in-progress' THEN 0 WHEN 'blocked' THEN 1 WHEN 'paused' THEN 2
                WHEN 'planned' THEN 3 WHEN 'closed' THEN CASE
                    WHEN json_extract(n.data,'$.disposition')='rejected' THEN 5 ELSE 4 END END END,
            CASE WHEN n.kind = 'task' THEN COALESCE(
                ROUND((julianday('9999-12-31T23:59:59.999Z')
                    - julianday(h.recorded_at))
                    * 86400000), 999999999999999) ELSE 0 END,
            n.label,n.kind),n.current_status
        FROM work_nodes n
        JOIN entry_status_history h ON h.id=(
            SELECT id FROM entry_status_history WHERE entry_id=n.id ORDER BY id DESC LIMIT 1)
        WHERE n.parent=0)";
