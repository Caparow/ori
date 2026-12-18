CREATE INDEX event_activity_owner ON work_events(owner,coalesce(json_extract(event,'$.recorded_at'),json_extract(event,'$.recorded_date'),'') DESC,id DESC);
CREATE INDEX status_source_event ON entry_status_history(source_event) WHERE source_event IS NOT NULL;
