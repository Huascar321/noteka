use crate::{
    contracts::*,
    error::*,
    workspace::{Workspace, hash, id, now},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read, Write},
    path::Path,
};

pub const MAX_ATTACHMENT_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ICON_BYTES: usize = 1024 * 1024;
const MAX_ICON_DECODE_BYTES: usize = 32 * 1024 * 1024;

pub(crate) fn metadata(conn: &Connection, id: &str) -> Result<Attachment> {
    let a = conn.query_row(
        "SELECT id,name,mime,bytes,sha256 FROM attachments WHERE id=?1",
        [id],
        |r| {
            Ok(Attachment {
                id: r.get(0)?,
                name: r.get(1)?,
                mime: r.get(2)?,
                bytes: u64::from(r.get::<_, u32>(3)?),
                sha256: r.get(4)?,
            })
        },
    )?;
    validate_metadata(&a)?;
    Ok(a)
}
fn validate_metadata(a: &Attachment) -> Result<()> {
    if uuid::Uuid::parse_str(&a.id).is_err()
        || a.id.contains(['/', '\\'])
        || a.bytes > MAX_ATTACHMENT_BYTES
        || a.sha256.len() != 64
        || !a.sha256.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(CoreError::new(
            ErrorCode::StorageError,
            "Invalid attachment metadata.",
        ));
    }
    Ok(())
}
pub(crate) fn all(conn: &Connection) -> Result<Vec<Attachment>> {
    let mut stmt = conn.prepare("SELECT id FROM attachments ORDER BY id")?;
    let ids = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    ids.iter().map(|id| metadata(conn, id)).collect()
}
pub(crate) fn verify(root: &Path, a: &Attachment) -> Result<()> {
    validate_metadata(a)?;
    let dir = root.join("attachments");
    if !fs::symlink_metadata(&dir)?.file_type().is_dir() {
        return Err(CoreError::new(
            ErrorCode::StorageError,
            "The originals directory is not a regular directory.",
        ));
    }
    let p = dir.join(&a.id);
    let m = fs::symlink_metadata(&p)?;
    if !m.file_type().is_file() || m.len() != a.bytes || hash(&p)? != a.sha256 {
        return Err(CoreError::new(
            ErrorCode::StorageError,
            "The original is missing or has changed. References were preserved.",
        ));
    }
    Ok(())
}
pub(crate) fn copy_original(source: &Path, destination: &Path, a: &Attachment) -> Result<()> {
    verify(source, a)?;
    fs::create_dir_all(destination.join("attachments"))?;
    let p = destination.join("attachments").join(&a.id);
    let mut from = fs::File::open(source.join("attachments").join(&a.id))?;
    let mut to = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&p)?;
    std::io::copy(
        &mut Read::by_ref(&mut from).take(MAX_ATTACHMENT_BYTES + 1),
        &mut to,
    )?;
    to.sync_all()?;
    verify(destination, a)
}
fn mime(header: &[u8]) -> &'static str {
    if header.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if header.starts_with(b"\xff\xd8\xff") {
        "image/jpeg"
    } else if header.starts_with(b"GIF87a") || header.starts_with(b"GIF89a") {
        "image/gif"
    } else if header.starts_with(b"RIFF") && header.get(8..12) == Some(b"WEBP") {
        "image/webp"
    } else if header.starts_with(b"%PDF-") {
        "application/pdf"
    } else {
        "application/octet-stream"
    }
}
impl Workspace {
    pub fn attachment_import(&mut self, input: ImportAttachment) -> Result<Attachment> {
        let path = Path::new(&input.source_path);
        if !fs::metadata(path)?.is_file() {
            return Err(CoreError::validation("The source is not a regular file."));
        }
        let source = fs::File::open(path)?;
        if !source.metadata()?.is_file() || source.metadata()?.len() > MAX_ATTACHMENT_BYTES {
            return Err(CoreError::validation("Import a regular file up to 64 MiB."));
        }
        let name = path
            .file_name()
            .map(|part| part.to_string_lossy().into_owned())
            .unwrap_or_else(|| "archivo".into());
        self.store_attachment(name, source, None)
    }

    pub fn attachment_import_icon(&mut self, input: ImportIconAttachment) -> Result<Attachment> {
        if input.name.trim().is_empty()
            || input.name.len() > 255
            || input.name.contains(['/', '\\'])
            || input.name.chars().any(char::is_control)
        {
            return Err(CoreError::validation("Choose a file with a valid name."));
        }
        let invalid = || CoreError::validation("Choose a valid PNG or SVG image of up to 1 MiB.");
        if input.base64.len() > MAX_ICON_BYTES.div_ceil(3) * 4 {
            return Err(invalid());
        }
        let bytes = STANDARD.decode(&input.base64).map_err(|_| invalid())?;
        if bytes.is_empty() || bytes.len() > MAX_ICON_BYTES {
            return Err(invalid());
        }
        let format = if mime(&bytes) == "image/png" {
            let decoder = png::Decoder::new_with_limits(
                Cursor::new(&bytes),
                png::Limits {
                    bytes: MAX_ICON_DECODE_BYTES,
                },
            );
            let mut reader = decoder.read_info().map_err(|_| invalid())?;
            let size = reader
                .output_buffer_size()
                .filter(|&size| size <= MAX_ICON_DECODE_BYTES)
                .ok_or_else(invalid)?;
            reader
                .next_frame(&mut vec![0; size])
                .map_err(|_| invalid())?;
            "image/png"
        } else {
            let svg = std::str::from_utf8(&bytes).map_err(|_| invalid())?;
            let options = roxmltree::ParsingOptions {
                nodes_limit: 20_000,
                ..Default::default()
            };
            let document =
                roxmltree::Document::parse_with_options(svg, options).map_err(|_| invalid())?;
            if !document
                .root_element()
                .has_tag_name(("http://www.w3.org/2000/svg", "svg"))
            {
                return Err(invalid());
            }
            "image/svg+xml"
        };
        self.store_attachment(input.name, bytes.as_slice(), Some(format))
    }

    fn store_attachment(
        &mut self,
        name: String,
        mut source: impl Read,
        known_mime: Option<&str>,
    ) -> Result<Attachment> {
        let dir = self.path.join("attachments");
        fs::create_dir_all(&dir)?;
        if !fs::symlink_metadata(&dir)?.file_type().is_dir() {
            return Err(CoreError::validation("Unsafe attachment directory."));
        }
        let mut stage = tempfile::NamedTempFile::new_in(&dir)?;
        let mut digest = Sha256::new();
        let mut bytes = 0u64;
        let mut header = vec![];
        let mut buffer = [0; 65536];
        loop {
            let n = source.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            bytes += n as u64;
            if bytes > MAX_ATTACHMENT_BYTES {
                return Err(CoreError::validation("The file grew beyond 64 MiB."));
            }
            if header.is_empty() {
                header.extend_from_slice(&buffer[..n.min(16)]);
            }
            digest.update(&buffer[..n]);
            stage.write_all(&buffer[..n])?;
        }
        stage.as_file().sync_all()?;
        let a = Attachment {
            id: id(),
            name,
            mime: known_mime.unwrap_or_else(|| mime(&header)).into(),
            bytes,
            sha256: format!("{:x}", digest.finalize()),
        };
        let managed = dir.join(&a.id);
        stage
            .persist_noclobber(&managed)
            .map_err(|e| CoreError::from(e.error))?;
        let result = (|| -> Result<()> {
            fs::File::open(&dir)?.sync_all()?;
            verify(&self.path, &a)?;
            self.conn.execute(
                "INSERT INTO attachments VALUES (?1,?2,?3,?4,?5,?6)",
                params![a.id, a.name, a.mime, a.bytes as i64, a.sha256, now()],
            )?;
            Ok(())
        })();
        if let Err(e) = result {
            let _ = fs::remove_file(managed);
            return Err(e);
        }
        Ok(a)
    }
    pub fn attachment_read(&self, input: IdInput) -> Result<AttachmentData> {
        let a = metadata(&self.conn, &input.id)?;
        verify(&self.path, &a)?;
        let bytes = fs::read(self.path.join("attachments").join(&a.id))?;
        if bytes.len() as u64 != a.bytes || format!("{:x}", Sha256::digest(&bytes)) != a.sha256 {
            return Err(CoreError::new(
                ErrorCode::StorageError,
                "The original changed while it was being read.",
            ));
        }
        Ok(AttachmentData {
            attachment: a,
            base64: STANDARD.encode(bytes),
        })
    }
}
