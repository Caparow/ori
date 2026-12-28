use crate::ori::api::attention_item::AttentionItem;
use crate::ori::api::dashboard_counts::DashboardCounts;
use crate::ori::api::decision_summary::DecisionSummary;
use crate::ori::api::event::Event;
use crate::ori::api::more_attention::MoreAttention;
use crate::ori::api::project_summary::ProjectSummary;
use crate::ori::api::review_gate::ReviewGate;
use crate::ori::api::task_summary::TaskSummary;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Out {
    pub project: Option<String>,
    pub key: Option<String>,
    pub generation: Option<i64>,
    pub flow_states: Option<BTreeMap<String, i64>>,
    pub counts: DashboardCounts,
    pub counts_complete: bool,
    pub more: MoreAttention,
    pub decisions_open: Vec<DecisionSummary>,
    pub blocked: Vec<AttentionItem>,
    pub in_progress: Vec<AttentionItem>,
    pub needs_input: Vec<AttentionItem>,
    pub reviews: Option<Vec<ReviewGate>>,
    pub recent: Vec<Event>,
    pub last_activity_at: Option<String>,
    pub items: Vec<TaskSummary>,
    pub projects: Vec<ProjectSummary>,
    pub priority_items: Vec<TaskSummary>,
    pub next_cursor: Option<String>,
}









impl Out {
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
    pub fn encode_json(&self, ctx: &crate::baboon_runtime::BaboonCodecContext) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let mut obj = serde_json::Map::new();
        obj.insert("project".to_string(), match &self.project {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("key".to_string(), match &self.key {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("generation".to_string(), match &self.generation {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        obj.insert("flowStates".to_string(), match &self.flow_states {
            None => serde_json::Value::Null,
            Some(v) => {
            let mut entries = serde_json::Map::new();
            for (k, v) in ((*v)).iter() {
                entries.insert(((*k)).clone(), serde_json::Value::String(((*v)).to_string()));
            }
            serde_json::Value::Object(entries)
        },
        });
        obj.insert("counts".to_string(), self.counts.encode_json(ctx)?);
        obj.insert("countsComplete".to_string(), serde_json::to_value(&self.counts_complete).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("more".to_string(), self.more.encode_json(ctx)?);
        obj.insert("decisionsOpen".to_string(), {
            let mut items = Vec::new();
            for item in (self.decisions_open).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("blocked".to_string(), {
            let mut items = Vec::new();
            for item in (self.blocked).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("inProgress".to_string(), {
            let mut items = Vec::new();
            for item in (self.in_progress).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("needsInput".to_string(), {
            let mut items = Vec::new();
            for item in (self.needs_input).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("reviews".to_string(), match &self.reviews {
            None => serde_json::Value::Null,
            Some(v) => {
            let mut items = Vec::new();
            for item in ((*v)).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        },
        });
        obj.insert("recent".to_string(), {
            let mut items = Vec::new();
            for item in (self.recent).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("lastActivityAt".to_string(), match &self.last_activity_at {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("items".to_string(), {
            let mut items = Vec::new();
            for item in (self.items).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("projects".to_string(), {
            let mut items = Vec::new();
            for item in (self.projects).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("priorityItems".to_string(), {
            let mut items = Vec::new();
            for item in (self.priority_items).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("nextCursor".to_string(), match &self.next_cursor {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "Out")?;
        Ok(Self {
            project: match obj.get("project") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?),
            },
            key: match obj.get("key") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?),
            },
            generation: match obj.get("generation") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "Out")?),
            },
            flow_states: match obj.get("flowStates") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some({
                let mut entries = std::collections::BTreeMap::new();
                for (k, v) in crate::baboon_runtime::json_tools::expect_object(v, "Out")?.iter() {
                    entries.insert((k).clone(), crate::baboon_runtime::json_tools::read_i64(v, "Out")?);
                }
                entries
            }),
            },
            counts: DashboardCounts::decode_json(ctx, crate::baboon_runtime::json_tools::field(obj, "counts", "Out")?)?,
            counts_complete: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "countsComplete", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
            more: MoreAttention::decode_json(ctx, crate::baboon_runtime::json_tools::field(obj, "more", "Out")?)?,
            decisions_open: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "decisionsOpen", "Out")?, "Out")?.iter() {
                    items.push(DecisionSummary::decode_json(ctx, item)?);
                }
                items
            },
            blocked: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "blocked", "Out")?, "Out")?.iter() {
                    items.push(AttentionItem::decode_json(ctx, item)?);
                }
                items
            },
            in_progress: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "inProgress", "Out")?, "Out")?.iter() {
                    items.push(AttentionItem::decode_json(ctx, item)?);
                }
                items
            },
            needs_input: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "needsInput", "Out")?, "Out")?.iter() {
                    items.push(AttentionItem::decode_json(ctx, item)?);
                }
                items
            },
            reviews: match obj.get("reviews") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some({
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(v, "Out")?.iter() {
                    items.push(ReviewGate::decode_json(ctx, item)?);
                }
                items
            }),
            },
            recent: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "recent", "Out")?, "Out")?.iter() {
                    items.push(Event::decode_json(ctx, item)?);
                }
                items
            },
            last_activity_at: match obj.get("lastActivityAt") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?),
            },
            items: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "items", "Out")?, "Out")?.iter() {
                    items.push(TaskSummary::decode_json(ctx, item)?);
                }
                items
            },
            projects: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "projects", "Out")?, "Out")?.iter() {
                    items.push(ProjectSummary::decode_json(ctx, item)?);
                }
                items
            },
            priority_items: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "priorityItems", "Out")?, "Out")?.iter() {
                    items.push(TaskSummary::decode_json(ctx, item)?);
                }
                items
            },
            next_cursor: match obj.get("nextCursor") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?),
            },
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for Out {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        16
    }
}

impl crate::baboon_runtime::BaboonBinEncode for Out {
    fn encode_ueba(&self, ctx: &crate::baboon_runtime::BaboonCodecContext, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        let value = self;
        if ctx.use_indices() {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x01)?;
            let mut buffer: Vec<u8> = Vec::new();
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.project {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.key {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.generation {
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
                match &value.flow_states {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    crate::baboon_runtime::bin_tools::write_i32(&mut buffer, v.len() as i32)?;
                    for (k, v) in (v).iter() {
                        k.encode_ueba(ctx, &mut buffer)?;
                        v.encode_ueba(ctx, &mut buffer)?;
                    }
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                value.counts.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                
                value.counts_complete.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.more.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 6) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.decisions_open.len() as i32)?;
            for item in (value.decisions_open).iter() {
                item.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.blocked.len() as i32)?;
            for item in (value.blocked).iter() {
                item.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.in_progress.len() as i32)?;
            for item in (value.in_progress).iter() {
                item.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.needs_input.len() as i32)?;
            for item in (value.needs_input).iter() {
                item.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.reviews {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    crate::baboon_runtime::bin_tools::write_i32(&mut buffer, v.len() as i32)?;
                    for item in (v).iter() {
                        item.encode_ueba(ctx, &mut buffer)?;
                    }
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.recent.len() as i32)?;
            for item in (value.recent).iter() {
                item.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.last_activity_at {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.items.len() as i32)?;
            for item in (value.items).iter() {
                item.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.projects.len() as i32)?;
            for item in (value.projects).iter() {
                item.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.priority_items.len() as i32)?;
            for item in (value.priority_items).iter() {
                item.encode_ueba(ctx, &mut buffer)?;
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.next_cursor {
                None => crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(&mut buffer, 1)?;
                    v.encode_ueba(ctx, &mut buffer)?;
                }
            }
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            writer.write_all(&buffer)?;
        } else {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x00)?;
            match &value.project {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.key {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.generation {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.flow_states {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    crate::baboon_runtime::bin_tools::write_i32(writer, v.len() as i32)?;
                    for (k, v) in (v).iter() {
                        k.encode_ueba(ctx, writer)?;
                        v.encode_ueba(ctx, writer)?;
                    }
                }
            }
            value.counts.encode_ueba(ctx, writer)?;
            value.counts_complete.encode_ueba(ctx, writer)?;
            value.more.encode_ueba(ctx, writer)?;
            crate::baboon_runtime::bin_tools::write_i32(writer, value.decisions_open.len() as i32)?;
            for item in (value.decisions_open).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            crate::baboon_runtime::bin_tools::write_i32(writer, value.blocked.len() as i32)?;
            for item in (value.blocked).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            crate::baboon_runtime::bin_tools::write_i32(writer, value.in_progress.len() as i32)?;
            for item in (value.in_progress).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            crate::baboon_runtime::bin_tools::write_i32(writer, value.needs_input.len() as i32)?;
            for item in (value.needs_input).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            match &value.reviews {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    crate::baboon_runtime::bin_tools::write_i32(writer, v.len() as i32)?;
                    for item in (v).iter() {
                        item.encode_ueba(ctx, writer)?;
                    }
                }
            }
            crate::baboon_runtime::bin_tools::write_i32(writer, value.recent.len() as i32)?;
            for item in (value.recent).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            match &value.last_activity_at {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            crate::baboon_runtime::bin_tools::write_i32(writer, value.items.len() as i32)?;
            for item in (value.items).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            crate::baboon_runtime::bin_tools::write_i32(writer, value.projects.len() as i32)?;
            for item in (value.projects).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            crate::baboon_runtime::bin_tools::write_i32(writer, value.priority_items.len() as i32)?;
            for item in (value.priority_items).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            match &value.next_cursor {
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

impl crate::baboon_runtime::BaboonBinDecode for Out {
    fn decode_ueba(ctx: &crate::baboon_runtime::BaboonCodecContext, reader: &mut dyn std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        let (_header, index) = <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::read_index(ctx, reader)?;
        if ctx.use_indices() {
            if index.len() != <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::index_elements_count(ctx) as usize { return Err("Unexpected UEBA index count".into()); }
        }
        let project = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let key = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let generation = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        let flow_states = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some({
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| {
                let k = crate::baboon_runtime::bin_tools::read_string(reader)?;
                let v = crate::baboon_runtime::bin_tools::read_i64(reader)?;
                Ok((k, v))
            }).collect::<Result<std::collections::BTreeMap<_, _>, Box<dyn std::error::Error>>>()?
        }) }
        };
        let counts = DashboardCounts::decode_ueba(ctx, reader)?;
        let counts_complete = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let more = MoreAttention::decode_ueba(ctx, reader)?;
        let decisions_open = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(DecisionSummary::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let blocked = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(AttentionItem::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let in_progress = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(AttentionItem::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let needs_input = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(AttentionItem::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let reviews = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some({
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(ReviewGate::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        }) }
        };
        let recent = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(Event::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let last_activity_at = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let items = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(TaskSummary::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let projects = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(ProjectSummary::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let priority_items = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(TaskSummary::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let next_cursor = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        Ok(Out {
            project,
            key,
            generation,
            flow_states,
            counts,
            counts_complete,
            more,
            decisions_open,
            blocked,
            in_progress,
            needs_input,
            reviews,
            recent,
            last_activity_at,
            items,
            projects,
            priority_items,
            next_cursor,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for Out {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/ProjectService/projectStatus#out" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for Out {}