//! The `phar://` stream wrapper, as far as the file functions in
//! [`super`] use it.
//!
//! `is_file()`, `is_dir()` and a recursive directory listing of a path
//! inside a Phar archive. Only the archive's manifest
//! (its entry names) is read, so compressed entries are listed too; the
//! signature is not checked. The `phar` crate was the existing reader,
//! but it needs `\r\n` after the stub's `__HALT_COMPILER(); ?>`, which the
//! default stub of PHP's `Phar` class leaves out.
//!
//! The layout, from PHP's manual ("Phar File Format"): the stub, ending
//! with `__HALT_COMPILER();` and an optional ` ?>` and line break, then
//! the manifest: its length (`u32`), the number of entries (`u32`), the
//! API version (`u16`), the global flags (`u32`), the alias and the
//! metadata (each a `u32` length and bytes), then per entry the name
//! (`u32` length and bytes), the sizes, time stamp, CRC32 and flags (five
//! `u32`s) and the metadata (`u32` length and bytes). Numbers are little
//! endian.
//!
//! A `phar://` path names the archive file and a path inside it:
//! `phar://<archive>/<entry>`. The archive is the shortest prefix of the
//! path, cut at a `/` or `\`, that is a file. A directory inside the
//! archive is any prefix of an entry name.
//!
//! Upstream: none

use std::path::Path;
use std::{fs, io};

/// The scheme of the Phar stream wrapper.
pub const SCHEME: &str = "phar://";

/// A `phar://` path split into its archive and the path inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PharPath<'a> {
    /// The archive file.
    pub archive: &'a str,
    /// The path inside the archive, without leading or trailing slashes;
    /// empty for the archive's root.
    pub inner: String,
}

/// Splits `path` when it is a `phar://` path to an archive that exists.
pub fn split(path: &str) -> Option<PharPath<'_>> {
    let rest = path.strip_prefix(SCHEME)?;
    let cut = rest
        .char_indices()
        .filter(|&(i, c)| i > 0 && (c == '/' || c == '\\'))
        .map(|(i, _)| i)
        .chain([rest.len()])
        .find(|&cut| Path::new(&rest[..cut]).is_file())?;
    Some(PharPath {
        archive: &rest[..cut],
        inner: rest[cut..].trim_matches(['/', '\\']).replace('\\', "/"),
    })
}

/// The entry names of the archive, as stored (`/`-separated).
pub fn entries(archive: &str) -> io::Result<Vec<String>> {
    manifest_names(&fs::read(archive)?).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("internal corruption of phar \"{archive}\""),
        )
    })
}

/// The entry names in the manifest of the archive `bytes`; `None` when
/// it is not a Phar archive.
fn manifest_names(bytes: &[u8]) -> Option<Vec<String>> {
    const HALT: &[u8] = b"__HALT_COMPILER();";
    let halt = bytes
        .windows(HALT.len())
        .position(|window| window == HALT)?;
    let mut rest = &bytes[halt + HALT.len()..];
    rest = rest.strip_prefix(b" ?>").unwrap_or(rest);
    rest = rest
        .strip_prefix(b"\r\n")
        .or_else(|| rest.strip_prefix(b"\n"))
        .unwrap_or(rest);

    let mut reader = Bytes(rest);
    let length = reader.u32()?;
    let mut manifest = Bytes(reader.take(length)?);
    let count = manifest.u32()?;
    manifest.take(2)?; // API version
    manifest.u32()?; // global flags
    let alias = manifest.u32()?;
    manifest.take(alias)?;
    let metadata = manifest.u32()?;
    manifest.take(metadata)?;

    let mut names = Vec::new();
    for _ in 0..count {
        let name_length = manifest.u32()?;
        let name = manifest.take(name_length)?;
        manifest.take(20)?; // sizes, time stamp, CRC32, flags
        let metadata = manifest.u32()?;
        manifest.take(metadata)?;
        names.push(
            String::from_utf8_lossy(name)
                .trim_start_matches('/')
                .to_owned(),
        );
    }
    Some(names)
}

/// A cursor over bytes; every read is `None` past the end.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, length: u32) -> Option<&'a [u8]> {
        let length = usize::try_from(length).ok()?;
        let (taken, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        Some(taken)
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
}

/// `is_file("phar://...")`.
pub fn is_file(path: &PharPath<'_>) -> bool {
    !path.inner.is_empty() && entries(path.archive).is_ok_and(|names| names.contains(&path.inner))
}

/// `is_dir("phar://...")`.
pub fn is_dir(path: &PharPath<'_>) -> bool {
    let Ok(names) = entries(path.archive) else {
        return false;
    };
    path.inner.is_empty()
        || names.iter().any(|name| {
            name.strip_prefix(&path.inner)
                .is_some_and(|rest| rest.starts_with('/'))
        })
}

/// The entries under the directory `path`, recursively: each one's path
/// inside the directory (`/`-separated), sorted by name as the Phar
/// directory stream lists them.
pub fn files_under(path: &PharPath<'_>) -> io::Result<Vec<String>> {
    let mut found: Vec<String> = entries(path.archive)?
        .into_iter()
        .filter_map(|name| {
            if path.inner.is_empty() {
                return Some(name);
            }
            name.strip_prefix(&path.inner)?
                .strip_prefix('/')
                .map(str::to_owned)
        })
        .collect();
    found.sort();
    Ok(found)
}
