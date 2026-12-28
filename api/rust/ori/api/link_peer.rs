

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LinkPeer {
    pub id: String,
    pub title: String,
    pub r#type: String,
    pub status: String,
    pub disposition: Option<String>,
    pub resolution: Option<String>,
    pub archived: bool,
    pub ancestor_historical: bool,
}









impl LinkPeer {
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
        obj.insert("id".to_string(), serde_json::to_value(&self.id).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("title".to_string(), serde_json::to_value(&self.title).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("type".to_string(), serde_json::to_value(&self.r#type).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("status".to_string(), serde_json::to_value(&self.status).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("disposition".to_string(), match &self.disposition {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("resolution".to_string(), match &self.resolution {
            None => serde_json::Value::Null,
            Some(v) => serde_json::to_value(&(*v)).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?,
        });
        obj.insert("archived".to_string(), serde_json::to_value(&self.archived).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        obj.insert("ancestorHistorical".to_string(), serde_json::to_value(&self.ancestor_historical).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))?);
        Ok(serde_json::Value::Object(obj))
    }

    /// JSON decode under a codec context, the counterpart of `encode_json`.
    pub fn decode_json(_ctx: &crate::baboon_runtime::BaboonCodecContext, wire: &serde_json::Value) -> Result<Self, crate::any_opaque::BaboonCodecError> {
        let obj = crate::baboon_runtime::json_tools::expect_object(wire, "LinkPeer")?;
        Ok(Self {
            id: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "id", "LinkPeer")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("LinkPeer: {}", e)))?,
            title: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "title", "LinkPeer")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("LinkPeer: {}", e)))?,
            r#type: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "type", "LinkPeer")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("LinkPeer: {}", e)))?,
            status: serde_json::from_value::<String>(crate::baboon_runtime::json_tools::field(obj, "status", "LinkPeer")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("LinkPeer: {}", e)))?,
            disposition: match obj.get("disposition") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("LinkPeer: {}", e)))?),
            },
            resolution: match obj.get("resolution") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => Some(serde_json::from_value::<String>(v.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("LinkPeer: {}", e)))?),
            },
            archived: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "archived", "LinkPeer")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("LinkPeer: {}", e)))?,
            ancestor_historical: serde_json::from_value::<bool>(crate::baboon_runtime::json_tools::field(obj, "ancestorHistorical", "LinkPeer")?.clone()).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("LinkPeer: {}", e)))?,
        })
    }
}

impl crate::baboon_runtime::BaboonBinCodecIndexed for LinkPeer {
    fn index_elements_count(_ctx: &crate::baboon_runtime::BaboonCodecContext) -> u16 {
        6
    }
}

impl crate::baboon_runtime::BaboonBinEncode for LinkPeer {
    fn encode_ueba(&self, ctx: &crate::baboon_runtime::BaboonCodecContext, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        let value = self;
        if ctx.use_indices() {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x01)?;
            let mut buffer: Vec<u8> = Vec::new();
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
                value.status.encode_ueba(ctx, &mut buffer)?;
                let after = buffer.len();
                let length = after - before;
                if !(length >= 1) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                if !(length <= 2147483647) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid UEBA field length: {}", length))); }
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(length).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
            }
            {
                let before = buffer.len();
                crate::baboon_runtime::bin_tools::write_i32(writer, i32::try_from(before).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?)?;
                match &value.disposition {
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
                
                value.archived.encode_ueba(ctx, &mut buffer)?;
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
            writer.write_all(&buffer)?;
        } else {
            crate::baboon_runtime::bin_tools::write_byte(writer, 0x00)?;
            value.id.encode_ueba(ctx, writer)?;
            value.title.encode_ueba(ctx, writer)?;
            value.r#type.encode_ueba(ctx, writer)?;
            value.status.encode_ueba(ctx, writer)?;
            match &value.disposition {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            match &value.resolution {
                None => crate::baboon_runtime::bin_tools::write_byte(writer, 0)?,
                Some(v) => {
                    crate::baboon_runtime::bin_tools::write_byte(writer, 1)?;
                    v.encode_ueba(ctx, writer)?;
                }
            }
            value.archived.encode_ueba(ctx, writer)?;
            value.ancestor_historical.encode_ueba(ctx, writer)?;
        }
        Ok(())
    }
}

impl crate::baboon_runtime::BaboonBinDecode for LinkPeer {
    fn decode_ueba(ctx: &crate::baboon_runtime::BaboonCodecContext, reader: &mut dyn std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        let (_header, index) = <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::read_index(ctx, reader)?;
        if ctx.use_indices() {
            if index.len() != <Self as crate::baboon_runtime::BaboonBinCodecIndexed>::index_elements_count(ctx) as usize { return Err("Unexpected UEBA index count".into()); }
        }
        let id = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let title = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let r#type = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let status = crate::baboon_runtime::bin_tools::read_string(reader)?;
        let disposition = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let resolution = {
            let tag = crate::baboon_runtime::bin_tools::read_byte(reader)?;
            if tag == 0 { None } else { Some(crate::baboon_runtime::bin_tools::read_string(reader)?) }
        };
        let archived = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        let ancestor_historical = crate::baboon_runtime::bin_tools::read_bool(reader)?;
        Ok(LinkPeer {
            id,
            title,
            r#type,
            status,
            disposition,
            resolution,
            archived,
            ancestor_historical,
        })
    }
}

impl crate::baboon_runtime::BaboonGenerated for LinkPeer {
    fn baboon_domain_version() -> &'static str { "1.0.0" }
    fn baboon_domain_identifier() -> &'static str { "ori.api" }
    fn baboon_type_identifier() -> &'static str { "ori.api/:#LinkPeer" }
}

impl crate::baboon_runtime::BaboonGeneratedLatest for LinkPeer {}