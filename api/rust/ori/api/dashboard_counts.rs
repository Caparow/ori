use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DashboardCounts {
    pub open_tasks: i64,
    pub open_decisions: i64,
    pub answered_decisions: Option<i64>,
    pub all_decisions: Option<i64>,
    pub blocked: i64,
    pub in_progress: i64,
    pub needs_input: i64,
    pub running_flows: i64,
    pub waiting_flows: Option<i64>,
    pub attention: i64,
    pub states: BTreeMap<String, i64>,
    pub projects: i64,
    pub active_projects: i64,
    pub all_tasks: Option<i64>,
    pub archived_tasks: Option<i64>,
    pub artifacts: Option<i64>,
    pub flows: Option<i64>,
}









impl DashboardCounts {
    pub fn to_json(&self) -> Result<String, crate::any_opaque::BaboonCodecError> {
        Ok(self.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string())
    }

    pub fn to_json_pretty(&self) -> Result<String, crate::any_opaque::BaboonCodecError> {
        let value = self.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?;
        serde_json::to_string_pretty(&value)
            .map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }

    pub fn from_json(s: &str) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let value: serde_json::Value = serde_json::from_str(s)
            .map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Self::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &value)
    }

    pub fn to_json_value(&self) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        self.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)
    }

    pub fn from_json_value(v: serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        Self::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &v)
    }

    /// JSON encode under a codec context. Unlike `to_json_value`, this can transcode `any`
    /// fields that hold a UEBA payload, provided `ctx` carries a facade.
    pub fn encode_json(&self, _ctx: &crate::baboon_runtime::BaboonCodecContext) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let mut obj = serde_json::Map::new();
        obj.insert("openTasks".to_string(), serde_json::Value::String((self.open_tasks).to_string()));
        obj.insert("openDecisions".to_string(), serde_json::Value::String((self.open_decisions).to_string()));
        obj.insert("answeredDecisions".to_string(), match &self.answered_decisions {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        obj.insert("allDecisions".to_string(), match &self.all_decisions {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        obj.insert("blocked".to_string(), serde_json::Value::String((self.blocked).to_string()));
        obj.insert("inProgress".to_string(), serde_json::Value::String((self.in_progress).to_string()));
        obj.insert("needsInput".to_string(), serde_json::Value::String((self.needs_input).to_string()));
        obj.insert("runningFlows".to_string(), serde_json::Value::String((self.running_flows).to_string()));
        obj.insert("waitingFlows".to_string(), match &self.waiting_flows {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        obj.insert("attention".to_string(), serde_json::Value::String((self.attention).to_string()));
        obj.insert("states".to_string(), {
            let mut entries = serde_json::Map::new();
            for (k, v) in (self.states).iter() {
                entries.insert(((*k)).clone(), serde_json::Value::String(((*v)).to_string()));
            }
            serde_json::Value::Object(entries)
        });
        obj.insert("projects".to_string(), serde_json::Value::String((self.projects).to_string()));
        obj.insert("activeProjects".to_string(), serde_json::Value::String((self.active_projects).to_string()));
        obj.insert("allTasks".to_string(), match &self.all_tasks {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        obj.insert("archivedTasks".to_string(), match &self.archived_tasks {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        obj.insert("artifacts".to_string(), match &self.artifacts {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        obj.insert("flows".to_string(), match &self.flows {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(_ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "DashboardCounts")?;
        Ok(Self {
            open_tasks: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "openTasks", "DashboardCounts")?, "DashboardCounts")?,
            open_decisions: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "openDecisions", "DashboardCounts")?, "DashboardCounts")?,
            answered_decisions: match obj.get("answeredDecisions") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "DashboardCounts")?),
            },
            all_decisions: match obj.get("allDecisions") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "DashboardCounts")?),
            },
            blocked: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "blocked", "DashboardCounts")?, "DashboardCounts")?,
            in_progress: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "inProgress", "DashboardCounts")?, "DashboardCounts")?,
            needs_input: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "needsInput", "DashboardCounts")?, "DashboardCounts")?,
            running_flows: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "runningFlows", "DashboardCounts")?, "DashboardCounts")?,
            waiting_flows: match obj.get("waitingFlows") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "DashboardCounts")?),
            },
            attention: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "attention", "DashboardCounts")?, "DashboardCounts")?,
            states: {
                let mut entries = std::collections::BTreeMap::new();
                for (k, v) in crate::baboon_runtime::json_tools::expect_object(crate::baboon_runtime::json_tools::field(obj, "states", "DashboardCounts")?, "DashboardCounts")?.iter() {
                    entries.insert((k).clone(), crate::baboon_runtime::json_tools::read_i64(v, "DashboardCounts")?);
                }
                entries
            },
            projects: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "projects", "DashboardCounts")?, "DashboardCounts")?,
            active_projects: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "activeProjects", "DashboardCounts")?, "DashboardCounts")?,
            all_tasks: match obj.get("allTasks") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "DashboardCounts")?),
            },
            archived_tasks: match obj.get("archivedTasks") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "DashboardCounts")?),
            },
            artifacts: match obj.get("artifacts") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "DashboardCounts")?),
            },
            flows: match obj.get("flows") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "DashboardCounts")?),
            },
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for DashboardCounts {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        8
    }
}

impl crate::baboon_runtime::BaboonBinEncode for DashboardCounts {
    fn encode_ueba(&self, ctx: &crate::baboon_runtime::BaboonCodecContext, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        let value = self;
        if ctx.use_indices() {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x01)?;
            let mut buffer: Vec<u8> = Vec::new();
            {
                let before = buffer.len();
                
                value.open_tasks.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.open_decisions.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.answered_decisions {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !([9, 1].contains(&length)) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.all_decisions {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !([9, 1].contains(&length)) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                
                value.blocked.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.in_progress.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.needs_input.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.running_flows.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.waiting_flows {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !([9, 1].contains(&length)) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                
                value.attention.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.states.len() as i32)?;
            for (k, v) in (value.states).iter() {
                k.encode_ueba(ctx, &mut buffer)?;
                v.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                
                value.projects.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.active_projects.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.all_tasks {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !([9, 1].contains(&length)) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.archived_tasks {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !([9, 1].contains(&length)) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.artifacts {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !([9, 1].contains(&length)) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.flows {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !([9, 1].contains(&length)) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            writer.write_all(&buffer)?;
        } else {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x00)?;
            value.open_tasks.encode_ueba(ctx, writer)?;
            value.open_decisions.encode_ueba(ctx, writer)?;
            match &value.answered_decisions {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.all_decisions {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            value.blocked.encode_ueba(ctx, writer)?;
            value.in_progress.encode_ueba(ctx, writer)?;
            value.needs_input.encode_ueba(ctx, writer)?;
            value.running_flows.encode_ueba(ctx, writer)?;
            match &value.waiting_flows {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            value.attention.encode_ueba(ctx, writer)?;
            crate::baboon_runtime::bin_tools::write_i32(writer, value.states.len() as i32)?;
            for (k, v) in (value.states).iter() {
                k.encode_ueba(ctx, writer)?;
                v.encode_ueba(ctx, writer)?;
            }
            value.projects.encode_ueba(ctx, writer)?;
            value.active_projects.encode_ueba(ctx, writer)?;
            match &value.all_tasks {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.archived_tasks {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.artifacts {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.flows {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
        }
        Ok(())
    }
}

impl crate::baboon_runtime::BaboonBinDecode for DashboardCounts {
    fn decode_ueba(ctx: &crate::baboon_runtime::BaboonCodecContext, reader: &mut dyn std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        let (_header, index) = <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::read_index(ctx, reader)?;
        if ctx.use_indices() {
            if index.len() != <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::index_elements_count(ctx) as usize { return Err("Unexpected UEBA index count".into()); }
        }
        let open_tasks = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let open_decisions = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let answered_decisions = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        let all_decisions = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        let blocked = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let in_progress = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let needs_input = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let running_flows = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let waiting_flows = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        let attention = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let states = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| {
                let k = crate::baboon_runtime::bin_tools::read_string(reader)?;
                let v = crate::baboon_runtime::bin_tools::read_i64(reader)?;
                Ok((k, v))
            }).collect::<Result<std::collections::BTreeMap<_, _>, Box<dyn std::error::Error>>>()?
        };
        let projects = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let active_projects = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let all_tasks = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        let archived_tasks = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        let artifacts = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        let flows = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        Ok(DashboardCounts {
            open_tasks,
            open_decisions,
            answered_decisions,
            all_decisions,
            blocked,
            in_progress,
            needs_input,
            running_flows,
            waiting_flows,
            attention,
            states,
            projects,
            active_projects,
            all_tasks,
            archived_tasks,
            artifacts,
            flows,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for DashboardCounts {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/:#DashboardCounts" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for DashboardCounts {}