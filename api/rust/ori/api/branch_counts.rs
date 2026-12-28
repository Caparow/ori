

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BranchCounts {
    pub tasks: i64,
    pub open_decisions: i64,
    pub artifacts: i64,
    pub decisions: i64,
}









impl BranchCounts {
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
        obj.insert("tasks".to_string(), serde_json::Value::String((self.tasks).to_string()));
        obj.insert("openDecisions".to_string(), serde_json::Value::String((self.open_decisions).to_string()));
        obj.insert("artifacts".to_string(), serde_json::Value::String((self.artifacts).to_string()));
        obj.insert("decisions".to_string(), serde_json::Value::String((self.decisions).to_string()));
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(_ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "BranchCounts")?;
        Ok(Self {
            tasks: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "tasks", "BranchCounts")?, "BranchCounts")?,
            open_decisions: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "openDecisions", "BranchCounts")?, "BranchCounts")?,
            artifacts: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "artifacts", "BranchCounts")?, "BranchCounts")?,
            decisions: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "decisions", "BranchCounts")?, "BranchCounts")?,
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for BranchCounts {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        0
    }
}

impl crate::baboon_runtime::BaboonBinEncode for BranchCounts {
    fn encode_ueba(&self, ctx: &crate::baboon_runtime::BaboonCodecContext, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        let value = self;
        if ctx.use_indices() {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x01)?;
            let mut buffer: Vec<u8> = Vec::new();
            {
                let before = buffer.len();
                
                value.tasks.encode_ueba(ctx, &mut buffer)?;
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
                
                value.artifacts.encode_ueba(ctx, &mut buffer)?;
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
            writer.write_all(&buffer)?;
        } else {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x00)?;
            value.tasks.encode_ueba(ctx, writer)?;
            value.open_decisions.encode_ueba(ctx, writer)?;
            value.artifacts.encode_ueba(ctx, writer)?;
            value.decisions.encode_ueba(ctx, writer)?;
        }
        Ok(())
    }
}

impl crate::baboon_runtime::BaboonBinDecode for BranchCounts {
    fn decode_ueba(ctx: &crate::baboon_runtime::BaboonCodecContext, reader: &mut dyn std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        let (_header, index) = <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::read_index(ctx, reader)?;
        if ctx.use_indices() {
            if index.len() != <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::index_elements_count(ctx) as usize { return Err("Unexpected UEBA index count".into()); }
        }
        let tasks = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let open_decisions = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let artifacts = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let decisions = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        Ok(BranchCounts {
            tasks,
            open_decisions,
            artifacts,
            decisions,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for BranchCounts {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/:#BranchCounts" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for BranchCounts {}