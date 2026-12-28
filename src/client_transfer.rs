use crate::{limits::ARTIFACT_CHUNK, operations::into_arguments, records};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use rustix::fs::{self, AtFlags, Mode, OFlags};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::hash::{BuildHasher, RandomState};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

pub(crate) trait OperationClient: Sync {
    fn operation(
        &self,
        name: &str,
        args: Map<String, Value>,
    ) -> impl std::future::Future<Output = Result<Value>> + Send;
}
struct Client<'a, C> {
    peer: &'a C,
    project: String,
}
pub(crate) enum FileTransfer {
    StoreArtifact,
    SaveArtifact,
}
pub(crate) async fn transfer_file(
    peer: &impl OperationClient,
    project: String,
    kind: FileTransfer,
    args: Map<String, Value>,
    path: &Path,
) -> Result<Value> {
    let client = Client { peer, project };
    match kind {
        FileTransfer::StoreArtifact => client.store(args, path).await,
        FileTransfer::SaveArtifact => client.save(args, path).await,
    }
}
impl<C: OperationClient> Client<'_, C> {
    async fn call(&self, tool: &str, mut args: Map<String, Value>) -> Result<Value> {
        args.insert("project".into(), json!(self.project));
        self.peer.operation(tool, args).await
    }
    async fn send_chunks(
        &self,
        tool: &str,
        receipt: &Value,
        source: &mut (dyn Read + Send),
    ) -> Result<(u64, String)> {
        let handle = receipt["upload"]
            .as_str()
            .context("missing upload handle")?;
        let size = receipt["max_chunk_bytes"]
            .as_u64()
            .unwrap_or(ARTIFACT_CHUNK as u64)
            .min(ARTIFACT_CHUNK as u64) as usize;
        ensure!(size > 0, "invalid chunk bound");
        let mut buf = vec![0u8; size];
        let mut offset = 0u64;
        let mut digest = Sha256::new();
        loop {
            let mut n = 0;
            while n < size {
                match source.read(&mut buf[n..]) {
                    Ok(0) => break,
                    Ok(count) => n += count,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e.into()),
                }
            }
            if n == 0 {
                break;
            }
            let bytes = &buf[..n];
            digest.update(bytes);
            let mut args = json!({"upload":handle,"offset":offset,"bytes_base64":null,"sha256":records::digest(bytes)});
            args["bytes_base64"] = Value::String(STANDARD.encode(bytes));
            let result = self.call(tool, into_arguments(args)).await?;
            offset += n as u64;
            ensure!(
                result["next_offset"].as_u64() == Some(offset),
                "incorrect acknowledged offset"
            );
        }
        Ok((offset, records::hex(&digest.finalize())))
    }
    async fn store(mut self, mut args: Map<String, Value>, file: &Path) -> Result<Value> {
        let mut source = open_source(file)?;
        let filename = if file == Path::new("-") {
            "stdin"
        } else {
            file.file_name()
                .and_then(|s| s.to_str())
                .context("invalid source file name")?
        };
        args.entry("filename").or_insert(json!(filename));
        args.entry("name").or_insert(json!(filename));
        let author = args.remove("author");
        let request_key = args.get("request_key").cloned();
        if let Some(key) = request_key.as_ref().and_then(Value::as_str) {
            args.insert(
                "request_key".into(),
                json!(format!("begin-{}", records::digest(key.as_bytes()))),
            );
        }
        let r = self.call("artifact_upload_begin", args).await?;
        self.project = r["project"]
            .as_str()
            .context("missing upload project")?
            .to_owned();
        let (size, sha256) = self
            .send_chunks("artifact_upload_chunk", &r, &mut source)
            .await?;
        self.call("artifact_upload_finish", {
            let mut finish =
                into_arguments(json!({"upload":r["upload"],"size":size,"sha256":sha256}));
            if let Some(actor) = author {
                finish.insert("author".into(), actor);
            }
            if let Some(key) = request_key {
                finish.insert("request_key".into(), key);
            }
            finish
        })
        .await
    }
    async fn save(mut self, mut args: Map<String, Value>, dest: &Path) -> Result<Value> {
        ensure!(
            !dest.exists(),
            "destination already exists: {}",
            dest.display()
        );
        let parent = dest
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let parent = crate::filesystem::physical_directory(parent)?;
        let dest_name = dest.file_name().context("missing destination filename")?;
        let temp = DownloadFile::create(&parent)?;
        let mut output = &temp.file;
        let meta = self.call("artifact_show", args.clone()).await?;
        self.project = meta["project"]
            .as_str()
            .context("missing artifact project")?
            .to_owned();
        let expected = meta["sha256"]
            .as_str()
            .with_context(|| format!("external_reference: {}", meta["location"]))?;
        let declared_size = meta["size"].as_u64().context("missing artifact size")?;
        args.insert("revision".into(), meta["revision"].clone());
        let mut offset = 0;
        let mut hash = Sha256::new();
        loop {
            args.insert("offset".into(), json!(offset));
            args.insert("length".into(), json!(ARTIFACT_CHUNK));
            let r = self.call("artifact_read", args.clone()).await?;
            ensure!(
                r["project"] == self.project && r["offset"] == offset && r["size"] == declared_size,
                "artifact range changed"
            );
            let digest = r["sha256"].as_str().context("missing file digest")?;
            ensure!(expected == digest, "file digest changed");
            let bytes = STANDARD.decode(r["bytes_base64"].as_str().context("missing bytes")?)?;
            ensure!(
                bytes.len() <= ARTIFACT_CHUNK,
                "range exceeds requested size"
            );
            let next = offset + bytes.len() as u64;
            ensure!(
                r["next_offset"].as_u64() == Some(next)
                    || r["eof"] == true && r["next_offset"].is_null(),
                "invalid range offset"
            );
            output.write_all(&bytes)?;
            hash.update(&bytes);
            offset = next;
            if r["eof"] == true {
                break;
            }
            ensure!(!bytes.is_empty(), "range reader did not advance");
        }
        ensure!(declared_size == offset, "incomplete download");
        let digest = records::hex(&hash.finalize());
        ensure!(expected == digest, "download digest mismatch");
        temp.file.sync_all()?;
        fs::linkat(
            &parent,
            temp.name.as_str(),
            &parent,
            dest_name,
            AtFlags::empty(),
        )
        .with_context(|| format!("publish verified download {}", dest.display()))?;
        Ok(json!({"path":dest,"size":offset,"sha256":digest}))
    }
}

struct DownloadFile<'a> {
    parent: &'a File,
    name: String,
    file: File,
}
impl<'a> DownloadFile<'a> {
    fn create(parent: &'a File) -> Result<Self> {
        let random = RandomState::new();
        for attempt in 0..128 {
            let name = format!(".ori-download-{:016x}", random.hash_one(attempt));
            match fs::openat(
                parent,
                name.as_str(),
                OFlags::CREATE | OFlags::EXCL | OFlags::WRONLY | OFlags::CLOEXEC,
                Mode::RUSR | Mode::WUSR,
            ) {
                Ok(fd) => {
                    return Ok(Self {
                        parent,
                        name,
                        file: fd.into(),
                    });
                }
                Err(rustix::io::Errno::EXIST) => continue,
                Err(e) => return Err(e.into()),
            }
        }
        bail!("could not allocate a temporary download file")
    }
}
impl Drop for DownloadFile<'_> {
    fn drop(&mut self) {
        let _ = fs::unlinkat(self.parent, self.name.as_str(), AtFlags::empty());
    }
}
pub(crate) fn open_source(path: &Path) -> Result<Box<dyn Read + Send>> {
    if path == Path::new("-") {
        Ok(Box::new(io::stdin()))
    } else {
        Ok(Box::new(
            crate::filesystem::physical_file(path)
                .with_context(|| format!("open {}", path.display()))?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn upload_chunks_ignore_pipe_read_boundaries() -> Result<()> {
        struct Peer(std::sync::Mutex<Vec<(u64, Vec<u8>)>>);
        impl OperationClient for Peer {
            async fn operation(&self, _name: &str, args: Map<String, Value>) -> Result<Value> {
                let offset = args["offset"].as_u64().unwrap();
                let bytes = STANDARD.decode(args["bytes_base64"].as_str().unwrap())?;
                assert_eq!(args["sha256"], records::digest(&bytes));
                let next = offset + bytes.len() as u64;
                self.0.lock().unwrap().push((offset, bytes));
                Ok(json!({"next_offset":next}))
            }
        }
        let peer = Peer(Default::default());
        let client = Client {
            peer: &peer,
            project: "/project".into(),
        };
        let receipt = json!({"upload":"receipt","max_chunk_bytes":5});
        struct Interrupt(bool);
        impl Read for Interrupt {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                if std::mem::take(&mut self.0) {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                Ok(0)
            }
        }
        for boundary in 0..=11 {
            let bytes = b"abcdefghijk";
            let mut source = (&bytes[..boundary])
                .chain(Interrupt(true))
                .chain(&bytes[boundary..]);
            let result = client
                .send_chunks("artifact_upload_chunk", &receipt, &mut source)
                .await?;
            assert_eq!(result, (11, records::digest(bytes)));
            let chunks = std::mem::take(&mut *peer.0.lock().unwrap());
            assert_eq!(
                chunks,
                vec![
                    (0, b"abcde".to_vec()),
                    (5, b"fghij".to_vec()),
                    (10, b"k".to_vec())
                ]
            );
        }
        for bytes in [b"".as_slice(), b"abcde"] {
            let mut source = bytes;
            let result = client
                .send_chunks("artifact_upload_chunk", &receipt, &mut source)
                .await?;
            assert_eq!(result, (bytes.len() as u64, records::digest(bytes)));
            assert_eq!(peer.0.lock().unwrap().len(), usize::from(!bytes.is_empty()));
        }
        Ok(())
    }
}
