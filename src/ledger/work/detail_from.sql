-- Fragment, not standalone SQL: the tail of the task detail query assembled in work.rs.
FROM work_nodes n CROSS JOIN children JOIN ancestry a ON a.parent=0 JOIN work_nodes root ON root.id=a.id
JOIN task_ids root_id ON root_id.owner=root.id WHERE n.id=?1
