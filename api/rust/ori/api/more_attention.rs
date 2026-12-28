

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MoreAttention {
    pub decisions_open: bool,
    pub blocked: bool,
    pub in_progress: bool,
    pub needs_input: bool,
    pub reviews: bool,
}









impl MoreAttention {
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
        obj.insert("decisionsOpen".to_string(), serde_json::to_value(&self.decisions_open).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("blocked".to_string(), serde_json::to_value(&self.blocked).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("inProgress".to_string(), serde_json::to_value(&self.in_progress).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("needsInput".to_string(), serde_json::to_value(&self.needs_input).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("reviews".to_string(), serde_json::to_value(&self.reviews).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(_ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "MoreAttention")?;
        Ok(Self {
            decisions_open: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "decisionsOpen", "MoreAttention")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("MoreAttention: {}", e)))?,
            blocked: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "blocked", "MoreAttention")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("MoreAttention: {}", e)))?,
            in_progress: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "inProgress", "MoreAttention")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("MoreAttention: {}", e)))?,
            needs_input: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "needsInput", "MoreAttention")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("MoreAttention: {}", e)))?,
            reviews: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "reviews", "MoreAttention")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("MoreAttention: {}", e)))?,
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for MoreAttention {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        0
    }
}

impl crate::baboon_runtime::BaboonBinEncode for MoreAttention {
    fn encode_ueba(&self, ctx: &crate::baboon_runtime::BaboonCodecContext, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        let value = self;
        if ctx.use_indices() {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x01)?;
            let mut buffer: Vec<u8> = Vec::new();
            {
                let before = buffer.len();
                
                value.decisions_open.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.blocked.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.in_progress.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.needs_input.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.reviews.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            writer.write_all(&buffer)?;
        } else {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x00)?;
            value.decisions_open.encode_ueba(ctx, writer)?;
            value.blocked.encode_ueba(ctx, writer)?;
            value.in_progress.encode_ueba(ctx, writer)?;
            value.needs_input.encode_ueba(ctx, writer)?;
            value.reviews.encode_ueba(ctx, writer)?;
        }
        Ok(())
    }
}

impl crate::baboon_runtime::BaboonBinDecode for MoreAttention {
    fn decode_ueba(ctx: &crate::baboon_runtime::BaboonCodecContext, reader: &mut dyn std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        let (_header, index) = <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::read_index(ctx, reader)?;
        if ctx.use_indices() {
            if index.len() != <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::index_elements_count(ctx) as usize { return Err("Unexpected UEBA index count".into()); }
        }
        let decisions_open = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let blocked = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let in_progress = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let needs_input = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let reviews = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        Ok(MoreAttention {
            decisions_open,
            blocked,
            in_progress,
            needs_input,
            reviews,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for MoreAttention {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/:#MoreAttention" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for MoreAttention {}