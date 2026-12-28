use crate::ori::api::author::Author;
use crate::ori::api::option_preview::OptionPreview;
use crate::ori::api::task_ref::TaskRef;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DecisionSummary {
    pub project: String,
    pub id: String,
    pub parent: Option<String>,
    pub r#type: String,
    pub title: String,
    pub tags: Vec<String>,
    pub status: String,
    pub revision: i64,
    pub archived: bool,
    pub parent_title: Option<String>,
    pub asker: Option<Author>,
    pub created_at: Option<String>,
    pub root: TaskRef,
    pub reason: Option<String>,
    pub answered_at: Option<String>,
    pub desc: Option<String>,
    pub desc_truncated: bool,
    pub option_previews: Vec<OptionPreview>,
    pub options_total: i64,
    pub free_response: bool,
    pub ancestor_historical: bool,
    pub resolution: Option<String>,
    pub answer: Option<String>,
    pub answer_truncated: bool,
    pub chosen_option: Option<i64>,
    pub answerer: Option<Author>,
}









impl DecisionSummary {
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
        obj.insert("project".to_string(), serde_json::to_value(&self.project).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("id".to_string(), serde_json::to_value(&self.id).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("parent".to_string(), match &self.parent {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("type".to_string(), serde_json::to_value(&self.r#type).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("title".to_string(), serde_json::to_value(&self.title).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("tags".to_string(), {
            let mut items = Vec::new();
            for item in (self.tags).iter() {
                items.push(serde_json::to_value(&(*item)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("status".to_string(), serde_json::to_value(&self.status).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("revision".to_string(), serde_json::Value::String((self.revision).to_string()));
        obj.insert("archived".to_string(), serde_json::to_value(&self.archived).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("parentTitle".to_string(), match &self.parent_title {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("asker".to_string(), match &self.asker {
            None => serde_json::Value::Null,
            Some(v) => (*v).encode_json(ctx)?,
        });
        obj.insert("createdAt".to_string(), match &self.created_at {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("root".to_string(), self.root.encode_json(ctx)?);
        obj.insert("reason".to_string(), match &self.reason {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("answeredAt".to_string(), match &self.answered_at {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("desc".to_string(), match &self.desc {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("descTruncated".to_string(), serde_json::to_value(&self.desc_truncated).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("optionPreviews".to_string(), {
            let mut items = Vec::new();
            for item in (self.option_previews).iter() {
                items.push((*item).encode_json(ctx)?);
            }
            serde_json::Value::Array(items)
        });
        obj.insert("optionsTotal".to_string(), serde_json::Value::String((self.options_total).to_string()));
        obj.insert("freeResponse".to_string(), serde_json::to_value(&self.free_response).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("ancestorHistorical".to_string(), serde_json::to_value(&self.ancestor_historical).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("resolution".to_string(), match &self.resolution {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("answer".to_string(), match &self.answer {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("answerTruncated".to_string(), serde_json::to_value(&self.answer_truncated).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("chosenOption".to_string(), match &self.chosen_option {
            None => serde_json::Value::Null,
            Some(v) => serde_json::Value::String(((*v)).to_string()),
        });
        obj.insert("answerer".to_string(), match &self.answerer {
            None => serde_json::Value::Null,
            Some(v) => (*v).encode_json(ctx)?,
        });
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "DecisionSummary")?;
        Ok(Self {
            project: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "project", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            id: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "id", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            parent: match obj.get("parent") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?),
            },
            r#type: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "type", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            title: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "title", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            tags: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "tags", "DecisionSummary")?, "DecisionSummary")?.iter() {
                    items.push(serde_json::from_value::<String>(item.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?);
                }
                items
            },
            status: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "status", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            revision: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "revision", "DecisionSummary")?, "DecisionSummary")?,
            archived: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "archived", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            parent_title: match obj.get("parentTitle") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?),
            },
            asker: match obj.get("asker") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(Author::decode_json(ctx, v)?),
            },
            created_at: match obj.get("createdAt") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?),
            },
            root: TaskRef::decode_json(ctx, crate::baboon_runtime::json_tools::field(obj, "root", "DecisionSummary")?)?,
            reason: match obj.get("reason") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?),
            },
            answered_at: match obj.get("answeredAt") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?),
            },
            desc: match obj.get("desc") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?),
            },
            desc_truncated: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "descTruncated", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            option_previews: {
                let mut items = Vec::new();
                for item in crate::baboon_runtime::json_tools::expect_array(crate::baboon_runtime::json_tools::field(obj, "optionPreviews", "DecisionSummary")?, "DecisionSummary")?.iter() {
                    items.push(OptionPreview::decode_json(ctx, item)?);
                }
                items
            },
            options_total: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "optionsTotal", "DecisionSummary")?, "DecisionSummary")?,
            free_response: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "freeResponse", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            ancestor_historical: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "ancestorHistorical", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            resolution: match obj.get("resolution") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?),
            },
            answer: match obj.get("answer") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?),
            },
            answer_truncated: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "answerTruncated", "DecisionSummary")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("DecisionSummary: {}", e)))?,
            chosen_option: match obj.get("chosenOption") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(crate::baboon_runtime::json_tools::read_i64(v, "DecisionSummary")?),
            },
            answerer: match obj.get("answerer") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(Author::decode_json(ctx, v)?),
            },
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for DecisionSummary {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        19
    }
}

impl crate::baboon_runtime::BaboonBinEncode for DecisionSummary {
    fn encode_ueba(&self, ctx: &crate::baboon_runtime::BaboonCodecContext, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        let value = self;
        if ctx.use_indices() {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x01)?;
            let mut buffer: Vec<u8> = Vec::new();
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                value.project.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                value.id.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.parent {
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
                value.r#type.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                value.title.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.tags.len() as i32)?;
            for item in (value.tags).iter() {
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
                value.status.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                
                value.revision.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.archived.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.parent_title {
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
                match &value.asker {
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
                match &value.created_at {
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
                value.root.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.reason {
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
                match &value.answered_at {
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
                match &value.desc {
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
                
                value.desc_truncated.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                crate::baboon_runtime::bin_tools::write_i32(&mut buffer, value.option_previews.len() as i32)?;
            for item in (value.option_previews).iter() {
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
                
                value.options_total.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.free_response.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.ancestor_historical.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.resolution {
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
                match &value.answer {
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
                
                value.answer_truncated.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.chosen_option {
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
                match &value.answerer {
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
            value.project.encode_ueba(ctx, writer)?;
            value.id.encode_ueba(ctx, writer)?;
            match &value.parent {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            value.r#type.encode_ueba(ctx, writer)?;
            value.title.encode_ueba(ctx, writer)?;
            crate::baboon_runtime::bin_tools::write_i32(writer, value.tags.len() as i32)?;
            for item in (value.tags).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            value.status.encode_ueba(ctx, writer)?;
            value.revision.encode_ueba(ctx, writer)?;
            value.archived.encode_ueba(ctx, writer)?;
            match &value.parent_title {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.asker {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.created_at {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            value.root.encode_ueba(ctx, writer)?;
            match &value.reason {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.answered_at {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.desc {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            value.desc_truncated.encode_ueba(ctx, writer)?;
            crate::baboon_runtime::bin_tools::write_i32(writer, value.option_previews.len() as i32)?;
            for item in (value.option_previews).iter() {
                item.encode_ueba(ctx, writer)?;
            }
            value.options_total.encode_ueba(ctx, writer)?;
            value.free_response.encode_ueba(ctx, writer)?;
            value.ancestor_historical.encode_ueba(ctx, writer)?;
            match &value.resolution {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.answer {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            value.answer_truncated.encode_ueba(ctx, writer)?;
            match &value.chosen_option {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.answerer {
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

impl crate::baboon_runtime::BaboonBinDecode for DecisionSummary {
    fn decode_ueba(ctx: &crate::baboon_runtime::BaboonCodecContext, reader: &mut dyn std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        let (_header, index) = <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::read_index(ctx, reader)?;
        if ctx.use_indices() {
            if index.len() != <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::index_elements_count(ctx) as usize { return Err("Unexpected UEBA index count".into()); }
        }
        let project = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let id = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let parent = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let r#type = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let title = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let tags = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(crate::baboon_runtime::bin_tools::read_string(reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let status = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let revision = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let archived = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let parent_title = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let asker = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(Author::decode_ueba(ctx, reader)?) }
        };
        let created_at = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let root = TaskRef::decode_ueba(ctx, reader)?;
        let reason = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let answered_at = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let desc = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let desc_truncated = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let option_previews = {
            let count = crate::baboon_runtime::bin_tools::read_i32(reader)? as usize;
            (0..count).map(|_| Ok(OptionPreview::decode_ueba(ctx, reader)?)).collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?
        };
        let options_total = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let free_response = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let ancestor_historical = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let resolution = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let answer = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let answer_truncated = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let chosen_option = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_i64(reader)?) }
        };
        let answerer = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(Author::decode_ueba(ctx, reader)?) }
        };
        Ok(DecisionSummary {
            project,
            id,
            parent,
            r#type,
            title,
            tags,
            status,
            revision,
            archived,
            parent_title,
            asker,
            created_at,
            root,
            reason,
            answered_at,
            desc,
            desc_truncated,
            option_previews,
            options_total,
            free_response,
            ancestor_historical,
            resolution,
            answer,
            answer_truncated,
            chosen_option,
            answerer,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for DecisionSummary {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/:#DecisionSummary" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for DecisionSummary {}