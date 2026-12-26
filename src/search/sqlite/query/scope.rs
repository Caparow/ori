use super::*;

fn bound(value: &Option<String>) -> Result<Option<chrono::DateTime<chrono::FixedOffset>>> {
    value
        .as_ref()
        .map(|text| {
            chrono::DateTime::parse_from_rfc3339(text)
                .context("invalid_argument: expected RFC3339 date and time")
        })
        .transpose()
}

impl SearchQuery {
    pub(super) fn scope(&mut self, db: &Connection) -> Result<()> {
        ensure!(
            !self.owner_only || self.task.is_some(),
            "invalid_argument: owner_only requires task"
        );
        let since = bound(&self.since)?;
        let until = bound(&self.until)?;
        ensure!(
            since.zip(until).is_none_or(|(s, u)| s < u),
            "invalid_argument: since must precede until"
        );
        db.execute_batch(
            "CREATE TEMP TABLE selected(project TEXT PRIMARY KEY) WITHOUT ROWID;
            CREATE TEMP TABLE filters(name TEXT,value TEXT,PRIMARY KEY(name,value)) WITHOUT ROWID;",
        )?;
        let mut clauses = Vec::new();
        if let Some(tags) = &mut self.tag {
            ensure!(!tags.is_empty(), "invalid_argument: tag must not be empty");
            *tags = crate::vocabulary::normalize_tags(tags)?;
            db.execute(
                "INSERT INTO filters SELECT 'tag',value FROM json_each(?)",
                [serde_json::to_string(tags)?],
            )?;
            clauses.push(format!("(SELECT count(*) FROM search_owner_tags t WHERE t.project=s.project AND t.owner=s.owner
                AND t.tag IN (SELECT value FROM filters WHERE name='tag'))={}",tags.len()));
        }
        let mut owner = false;
        let mut part = false;
        for (column, list) in [
            ("e.kind", &mut self.r#type),
            ("d.status", &mut self.status),
            ("o.severity", &mut self.severity),
            ("o.finding_status", &mut self.finding_status),
            ("o.flow_state", &mut self.flow_state),
            ("o.decision_state", &mut self.decision_state),
            ("o.assignee", &mut self.assignee),
            ("s.kind", &mut self.source_kind),
            ("m.storage", &mut self.storage),
            ("m.field", &mut self.field),
            ("m.agent", &mut self.agent),
            ("m.session", &mut self.session),
            ("m.artifact", &mut self.artifact),
        ] {
            let Some(values) = list else { continue };
            values.sort();
            values.dedup();
            db.execute(
                "INSERT INTO filters SELECT ?1,value FROM json_each(?2)",
                params![column, serde_json::to_string(values)?],
            )?;
            clauses.push(format!(
                "{column} IN (SELECT value FROM filters WHERE name='{column}')"
            ));
            part |= column.starts_with("m.");
            owner |= !column.starts_with("m.") && column != "s.kind";
        }
        if let Some(value) = self.archived {
            let negation = if value { "" } else { "NOT " };
            clauses.push(format!(
                "{negation}EXISTS(SELECT 1 FROM search_owners a WHERE a.project=s.project AND a.owner=s.owner AND a.archived=1)"
            ));
        }
        for (column, choice) in [("o.blocking", self.blocking), ("m.history", self.history)] {
            if let Some(value) = choice {
                clauses.push(format!("{column}={}", i32::from(value)));
                part |= column == "m.history";
                owner |= column != "m.history";
            }
        }
        for (op, bound, raw) in [
            (">=", since, &mut self.since),
            ("<", until, &mut self.until),
        ] {
            if let Some(date) = bound {
                // Both comparisons use the first stored microsecond at or after the bound.
                let at = date.timestamp_micros()
                    + i64::from(!date.timestamp_subsec_nanos().is_multiple_of(1000));
                clauses.push(format!("m.recorded_at{op}{at}"));
                *raw = Some(date.to_utc().to_rfc3339());
                part = true;
            }
        }
        let mut joins = String::new();
        if owner {
            joins.push_str(" JOIN entries e USING(project,owner) JOIN entry_details d USING(project,owner) JOIN search_owners o USING(project,owner)");
        }
        if part {
            joins.push_str(" JOIN search_parts m ON m.source_id=s.id");
        }
        if self.active_only || self.task.is_some() {
            db.execute_batch("CREATE TEMP TABLE scoped(project TEXT,owner INTEGER,PRIMARY KEY(project,owner)) WITHOUT ROWID")?;
            joins.push_str(" JOIN scoped USING(project,owner)");
        }
        let mut sql = format!(
            "CREATE TEMP VIEW eligible AS SELECT s.* FROM sources s JOIN selected USING(project){joins}"
        );
        if !clauses.is_empty() {
            sql.push_str(&format!(" WHERE {}", clauses.join(" AND ")));
        }
        db.execute_batch(&sql)?;
        Ok(())
    }

    pub(super) fn select(&self, db: &Connection, project: &str, task: Option<i64>) -> Result<()> {
        db.execute("INSERT INTO selected VALUES(?)", [project])?;
        if self.active_only || self.task.is_some() {
            db.execute(
                "INSERT INTO scoped
              WITH RECURSIVE tree(owner,in_scope) AS (
                SELECT owner,?2 IS NULL OR owner=?2 FROM entries
                WHERE project=?1 AND parent=0 AND (NOT ?3 OR NOT closed)
                UNION ALL SELECT e.owner,(t.in_scope AND NOT ?4) OR e.owner=?2
                FROM tree t JOIN entries e ON e.parent=t.owner
                WHERE e.project=?1 AND (NOT ?3 OR NOT e.closed))
              SELECT ?1,owner FROM tree WHERE in_scope
              UNION ALL SELECT ?1,0 WHERE ?2 IS NULL",
                params![project, task, self.active_only, self.owner_only],
            )?;
        }
        Ok(())
    }
}
