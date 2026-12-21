

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Out {
    pub project: String,
    pub path: String,
    pub bytes_base64: String,
    pub offset: i64,
    pub eof: bool,
    pub next_offset: i64,
    pub size: i64,
    pub sha256: String,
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
    pub fn encode_json(&self, _ctx: &crate::baboon_runtime::BaboonCodecContext) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let mut obj = serde_json::Map::new();
        obj.insert("project".to_string(), serde_json::to_value(&self.project).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("path".to_string(), serde_json::to_value(&self.path).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("bytesBase64".to_string(), serde_json::to_value(&self.bytes_base64).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("offset".to_string(), serde_json::Value::String((self.offset).to_string()));
        obj.insert("eof".to_string(), serde_json::to_value(&self.eof).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("nextOffset".to_string(), serde_json::Value::String((self.next_offset).to_string()));
        obj.insert("size".to_string(), serde_json::Value::String((self.size).to_string()));
        obj.insert("sha256".to_string(), serde_json::to_value(&self.sha256).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(_ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "Out")?;
        Ok(Self {
            project: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "project", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
            path: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "path", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
            bytes_base64: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "bytesBase64", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
            offset: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "offset", "Out")?, "Out")?,
            eof: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "eof", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
            next_offset: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "nextOffset", "Out")?, "Out")?,
            size: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "size", "Out")?, "Out")?,
            sha256: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "sha256", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for Out {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        4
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
                value.path.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                value.bytes_base64.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                
                value.offset.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.eof.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.next_offset.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.size.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                value.sha256.encode_ueba(ctx, &mut buffer)?;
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
            value.path.encode_ueba(ctx, writer)?;
            value.bytes_base64.encode_ueba(ctx, writer)?;
            value.offset.encode_ueba(ctx, writer)?;
            value.eof.encode_ueba(ctx, writer)?;
            value.next_offset.encode_ueba(ctx, writer)?;
            value.size.encode_ueba(ctx, writer)?;
            value.sha256.encode_ueba(ctx, writer)?;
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
        let project = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let path = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let bytes_base64 = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let offset = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let eof = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let next_offset = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let size = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let sha256 = crate::baboon_runtime::bin_tools::read_string(reader)?;
        Ok(Out {
            project,
            path,
            bytes_base64,
            offset,
            eof,
            next_offset,
            size,
            sha256,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for Out {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/ArtifactService/artifactRead#out" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for Out {}