WITH RECURSIVE ancestry(id,parent,historical) AS (
    SELECT id,parent,archived OR current_status='closed' FROM work_nodes WHERE id=?1
    UNION ALL SELECT n.id,n.parent,n.archived OR n.current_status='closed' FROM ancestry a JOIN work_nodes n ON n.id=a.parent
), active(id) AS (
    SELECT ?1 UNION ALL SELECT c.id FROM active a CROSS JOIN work_nodes c ON c.parent=a.id WHERE c.archived=0 AND c.current_status<>'closed'
), branch(id) AS (
    SELECT ?1 UNION ALL SELECT c.id FROM branch b CROSS JOIN work_nodes c ON c.parent=b.id
), children AS (
    SELECT count(*) total,count(*) FILTER (WHERE kind='decision') decisions FROM work_nodes WHERE parent=?1
), pending AS (
    SELECT i.public_id,substr(json_extract(n.data,'$.title'),1,512) title,
        CASE json_extract(n.data,'$.author.kind') WHEN 'owner' THEN json_object('kind','owner')
        WHEN 'agent' THEN json_object('kind','agent','agent',substr(json_extract(n.data,'$.author.agent'),1,512),
            'session',substr(json_extract(n.data,'$.author.session'),1,512)) END asker,
        (SELECT recorded_at FROM entry_status_history WHERE entry_id=n.id ORDER BY id LIMIT 1) created_at
    FROM work_nodes n JOIN task_questions q ON q.owner=n.id JOIN task_ids i ON i.owner=n.id
    WHERE n.parent=?1 AND n.archived=0 AND n.current_status<>'closed' AND q.answer IS NULL ORDER BY n.ordinal,n.id LIMIT 1
)
SELECT (SELECT substr(json_extract(data,'$.title'),1,512) FROM work_nodes WHERE id=n.parent),
    root_id.public_id,substr(json_extract(root.data,'$.title'),1,512),
    (SELECT json_extract(event,'$.recorded_at') FROM work_events WHERE owner=?1 ORDER BY
        coalesce(json_extract(event,'$.recorded_at'),json_extract(event,'$.recorded_date'),'') DESC,id DESC LIMIT 1),
    (SELECT max(historical) FROM ancestry),
    CASE WHEN n.kind<>'decision' AND EXISTS(SELECT 1 FROM task_questions WHERE answer IS NULL)
        AND NOT EXISTS(SELECT 1 FROM ancestry WHERE historical)
    THEN EXISTS(SELECT 1 FROM active a JOIN task_questions q ON q.owner=a.id WHERE q.answer IS NULL) ELSE 0 END,
    CASE WHEN NOT EXISTS(SELECT 1 FROM ancestry WHERE historical) THEN
        (SELECT json_object('id',public_id,'title',title,'asker',json(asker),'created_at',created_at) FROM pending) END,
    children.total,children.decisions,
    CASE WHEN n.parent=0 THEN (SELECT count(*) FROM work_events e JOIN task_log_messages m ON m.event=e.id WHERE e.owner=?1) ELSE 0 END,
    (SELECT count(*) FROM artifact_names WHERE owner=?1),
    (SELECT count(*) FROM task_links WHERE source=?1)+(SELECT count(*) FROM task_links WHERE target=?1),
    CASE WHEN NOT EXISTS(SELECT 1 FROM ancestry WHERE historical) THEN
        (SELECT count(*) FROM active a JOIN task_questions q ON q.owner=a.id WHERE q.answer IS NULL) ELSE 0 END,
    (SELECT count(*) FROM branch b CROSS JOIN artifact_names f ON f.owner=b.id),
    (SELECT count(*) FROM branch b CROSS JOIN task_questions q ON q.owner=b.id)
FROM work_nodes n CROSS JOIN children JOIN ancestry a ON a.parent=0 JOIN work_nodes root ON root.id=a.id
JOIN task_ids root_id ON root_id.owner=root.id WHERE n.id=?1
