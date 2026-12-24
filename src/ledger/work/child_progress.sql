-- Fragment, not standalone SQL: two columns whose owner is the {owner} token, filled in by work.rs.
    (SELECT count(*) FILTER (WHERE current_status='closed') FROM work_nodes WHERE parent={owner} AND archived=0 AND kind<>'decision'),
    (SELECT count(*) FROM work_nodes WHERE parent={owner} AND archived=0 AND kind<>'decision')
