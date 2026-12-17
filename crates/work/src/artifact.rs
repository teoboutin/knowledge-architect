//! Immutable bytes stored before a Work transition publishes their reference.
//! The caller supplies the validated state directory. Interrupted writes may leave
//! unreferenced files. Only a complete, verified file can satisfy a reference.

use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// A content address and the expected number of bytes at that address.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Artifact {
    #[serde(deserialize_with = "digest_name")]
    digest: String,
    length: u64,
}

impl Artifact {
    /// The lowercase hexadecimal SHA-256 digest.
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// The original length in bytes.
    pub fn length(&self) -> u64 {
        self.length
    }

    /// Compute the address and byte count without publishing the content.
    /// This does not imply the bytes exist in a store.
    pub fn of(bytes: &[u8]) -> Self {
        const HEX: &[u8] = b"0123456789abcdef";
        let digest = Sha256::digest(bytes)
            .iter()
            .map(|&b| usize::from(b))
            .flat_map(|b| [char::from(HEX[b >> 4]), char::from(HEX[b & 15])])
            .collect();
        Self {
            digest,
            length: bytes.len() as u64,
        }
    }
}

/// A persisted name is a single canonical filename on every supported platform.
fn digest_name<'de, D: Deserializer<'de>>(input: D) -> Result<String, D::Error> {
    let name = String::deserialize(input)?;
    if name.len() == 64 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        Ok(name)
    } else {
        Err(serde::de::Error::custom("invalid artifact digest"))
    }
}

fn plain(path: &Path) -> Result<fs::Metadata, String> {
    super::store::plain(path)?.ok_or_else(|| format!("missing artifact path {}", path.display()))
}

fn check_directory(dir: &Path) -> Result<(), String> {
    if !plain(dir)?.is_dir() {
        return Err(format!("{} is not a directory", dir.display()));
    }
    Ok(())
}

pub(crate) fn publish(root: &Path, bytes: &[u8], artifact: &Artifact) -> Result<bool, String> {
    let dir = root.join("artifacts");
    match fs::create_dir(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(format!("cannot create {}: {e}", dir.display())),
    }
    check_directory(&dir)?;
    let path = dir.join(artifact.digest());
    let failure = |e| format!("cannot store {}: {e}", path.display());
    let mut temporary = tempfile::NamedTempFile::new_in(&dir).map_err(failure)?;
    temporary.write_all(bytes).map_err(failure)?;
    temporary.as_file().sync_all().map_err(failure)?;
    let created = match temporary.persist_noclobber(&path) {
        Ok(_) => true,
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {
            // Another writer may have won. A damaged copy stays available for inspection.
            read(root, artifact)?;
            false
        }
        Err(e) => return Err(failure(e.error)),
    };
    #[cfg(unix)]
    for directory in [dir.as_path(), root] {
        fs::File::open(directory)
            .and_then(|f| f.sync_all())
            .map_err(failure)?;
    }
    Ok(created)
}

pub(crate) fn read(root: &Path, artifact: &Artifact) -> Result<Vec<u8>, String> {
    read_in(&root.join("artifacts"), artifact)
}

pub(crate) fn read_in(dir: &Path, artifact: &Artifact) -> Result<Vec<u8>, String> {
    check_directory(dir)?;
    let path = dir.join(artifact.digest());
    let meta = plain(&path)?;
    if !meta.is_file() || meta.len() != artifact.length() {
        return Err(format!(
            "expected a {} byte file at {}",
            artifact.length(),
            path.display()
        ));
    }
    let bytes = fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if Artifact::of(&bytes) != *artifact {
        return Err(format!("artifact digest mismatch at {}", path.display()));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, bytes: &[u8]) -> Result<Artifact, String> {
        let artifact = Artifact::of(bytes);
        publish(root, bytes, &artifact)?;
        Ok(artifact)
    }

    /// A duplicate write reuses intact bytes. Missing or substituted bytes invalidate
    /// the reference, and a writer cannot silently replace the damaged copy.
    /// Mutation caught by skipping digest verification.
    #[test]
    fn published_bytes_remain_verifiable() {
        let temp = tempfile::TempDir::with_prefix("klarch-artifact-").unwrap();
        let root = temp.path();
        let id = put(root, b"abc").unwrap();
        assert_eq!(
            id.digest(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(id.length(), 3);
        assert_eq!(id, put(root, b"abc").unwrap());
        assert_eq!(read(root, &id).unwrap(), b"abc");
        let file = root.join("artifacts").join(id.digest());
        fs::write(&file, b"xyz").unwrap();
        assert!(read(root, &id).is_err());
        assert!(put(root, b"abc").is_err());
        assert_eq!(fs::read(&file).unwrap(), b"xyz");
        fs::remove_file(file).unwrap();
        assert!(read(root, &id).is_err());
    }

    /// An encoded digest cannot supply a path or a second spelling of a name.
    /// Mutation caught by allowing short digests.
    #[test]
    fn only_a_canonical_digest_is_accepted() {
        use serde::de::value::{Error, StrDeserializer};
        let parse = |s: &str| digest_name(StrDeserializer::<Error>::new(s));
        let valid = "a".repeat(64);
        assert_eq!(parse(&valid).unwrap(), valid);
        for bad in [
            "a".repeat(63),
            "A".repeat(64),
            format!("../{}", "a".repeat(61)),
        ] {
            assert!(parse(&bad).is_err());
        }
    }

    /// Neither an artifact nor its containing directory may redirect a reader or
    /// writer, even where the target holds exactly the requested bytes.
    #[cfg(unix)]
    /// Mutation caught by following links in the metadata query.
    #[test]
    fn redirected_artifacts_are_refused() {
        use std::os::unix::fs::symlink;
        let temp = tempfile::TempDir::with_prefix("klarch-redirect-").unwrap();
        let root = temp.path();
        let id = put(root, b"bytes").unwrap();
        let dir = root.join("artifacts");
        let file = dir.join(id.digest());
        let target = root.join("target");
        fs::rename(&file, &target).unwrap();
        symlink(&target, &file).unwrap();
        assert!(read(root, &id).is_err());
        assert!(put(root, b"bytes").is_err());
        fs::remove_file(&file).unwrap();
        fs::remove_dir(&dir).unwrap();
        symlink(root, &dir).unwrap();
        assert!(put(root, b"other").is_err());
        assert!(!root.join(Artifact::of(b"other").digest()).exists());
    }
}
