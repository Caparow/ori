

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TaskCounts {
    pub children: i64,
    pub child_done: i64,
    pub child_total: i64,
    pub decisions: i64,
    pub notes: i64,
    pub logs: i64,
    pub artifacts: i64,
    pub links: i64,
}









impl TaskCounts {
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
        obj.insert("children".to_string(), serde_json::Value::String((self.children).to_string()));
        obj.insert("childDone".to_string(), serde_json::Value::String((self.child_done).to_string()));
        obj.insert("childTotal".to_string(), serde_json::Value::String((self.child_total).to_string()));
        obj.insert("decisions".to_string(), serde_json::Value::String((self.decisions).to_string()));
        obj.insert("notes".to_string(), serde_json::Value::String((self.notes).to_string()));
        obj.insert("logs".to_string(), serde_json::Value::String((self.logs).to_string()));
        obj.insert("artifacts".to_string(), serde_json::Value::String((self.artifacts).to_string()));
        obj.insert("links".to_string(), serde_json::Value::String((self.links).to_string()));
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(_ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "TaskCounts")?;
        Ok(Self {
            children: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "children", "TaskCounts")?, "TaskCounts")?,
            child_done: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "childDone", "TaskCounts")?, "TaskCounts")?,
            child_total: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "childTotal", "TaskCounts")?, "TaskCounts")?,
            decisions: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "decisions", "TaskCounts")?, "TaskCounts")?,
            notes: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "notes", "TaskCounts")?, "TaskCounts")?,
            logs: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "logs", "TaskCounts")?, "TaskCounts")?,
            artifacts: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "artifacts", "TaskCounts")?, "TaskCounts")?,
            links: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "links", "TaskCounts")?, "TaskCounts")?,
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for TaskCounts {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        0
    }
}

impl crate::baboon_runtime::BaboonBinEncode for TaskCounts {
    fn encode_ueba(&self, ctx: &crate::baboon_runtime::BaboonCodecContext, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        let value = self;
        if ctx.use_indices() {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x01)?;
            let mut buffer: Vec<u8> = Vec::new();
            {
                let before = buffer.len();
                
                value.children.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.child_done.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.child_total.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.decisions.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.notes.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.logs.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.artifacts.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.links.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            writer.write_all(&buffer)?;
        } else {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x00)?;
            value.children.encode_ueba(ctx, writer)?;
            value.child_done.encode_ueba(ctx, writer)?;
            value.child_total.encode_ueba(ctx, writer)?;
            value.decisions.encode_ueba(ctx, writer)?;
            value.notes.encode_ueba(ctx, writer)?;
            value.logs.encode_ueba(ctx, writer)?;
            value.artifacts.encode_ueba(ctx, writer)?;
            value.links.encode_ueba(ctx, writer)?;
        }
        Ok(())
    }
}

impl crate::baboon_runtime::BaboonBinDecode for TaskCounts {
    fn decode_ueba(ctx: &crate::baboon_runtime::BaboonCodecContext, reader: &mut dyn std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        let (_header, index) = <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::read_index(ctx, reader)?;
        if ctx.use_indices() {
            if index.len() != <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::index_elements_count(ctx) as usize { return Err("Unexpected UEBA index count".into()); }
        }
        let children = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let child_done = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let child_total = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let decisions = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let notes = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let logs = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let artifacts = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let links = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        Ok(TaskCounts {
            children,
            child_done,
            child_total,
            decisions,
            notes,
            logs,
            artifacts,
            links,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for TaskCounts {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/:#TaskCounts" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for TaskCounts {}