

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Out {
    pub project: String,
    pub dry_run: bool,
    pub tasks: i64,
    pub artifacts: i64,
    pub versions: i64,
    pub snapshot: Option<String>,
    pub cleanup_pending: bool,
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
        obj.insert("dryRun".to_string(), serde_json::to_value(&self.dry_run).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("tasks".to_string(), serde_json::Value::String((self.tasks).to_string()));
        obj.insert("artifacts".to_string(), serde_json::Value::String((self.artifacts).to_string()));
        obj.insert("versions".to_string(), serde_json::Value::String((self.versions).to_string()));
        obj.insert("snapshot".to_string(), match &self.snapshot {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("cleanupPending".to_string(), serde_json::to_value(&self.cleanup_pending).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(_ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "Out")?;
        Ok(Self {
            project: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "project", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
            dry_run: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "dryRun", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
            tasks: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "tasks", "Out")?, "Out")?,
            artifacts: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "artifacts", "Out")?, "Out")?,
            versions: crate::baboon_runtime::json_tools::read_i64(crate::baboon_runtime::json_tools::field(obj, "versions", "Out")?, "Out")?,
            snapshot: match obj.get("snapshot") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?),
            },
            cleanup_pending: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "cleanupPending", "Out")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("Out: {}", e)))?,
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for Out {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        2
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
                
                value.dry_run.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                
                value.tasks.encode_ueba(ctx, &mut buffer)?;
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
                
                value.versions.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 8) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.snapshot {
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
                
                value.cleanup_pending.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length == 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                
            }
            writer.write_all(&buffer)?;
        } else {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x00)?;
            value.project.encode_ueba(ctx, writer)?;
            value.dry_run.encode_ueba(ctx, writer)?;
            value.tasks.encode_ueba(ctx, writer)?;
            value.artifacts.encode_ueba(ctx, writer)?;
            value.versions.encode_ueba(ctx, writer)?;
            match &value.snapshot {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            value.cleanup_pending.encode_ueba(ctx, writer)?;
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
        let dry_run = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let tasks = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let artifacts = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let versions = crate::baboon_runtime::bin_tools::read_i64(reader)?;
        let snapshot = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let cleanup_pending = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        Ok(Out {
            project,
            dry_run,
            tasks,
            artifacts,
            versions,
            snapshot,
            cleanup_pending,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for Out {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/ArtifactService/artifactDelete#out" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for Out {}