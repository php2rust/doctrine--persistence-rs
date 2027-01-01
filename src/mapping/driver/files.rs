//! The PHP file functions the locators and drivers use.
//!
//! `is_file()`, `is_dir()`, `realpath()`, `SplFileInfo::getBasename($suffix)` and a
//! `RecursiveIteratorIterator` over a `RecursiveDirectoryIterator` with
//! `LEAVES_ONLY` (files, in the order the file system lists them;
//! symbolic links to directories are not followed). Paths are PHP
//! strings; a file name that is not UTF-8 is read lossily.
//!
//! A `phar://` path is read from the Phar archive it names (see
//! [`phar`]); `realpath()` gives `false` for one, as PHP's does.
//!
//! A `vendor://` path is a file that is compiled into the program (see
//! [`embedded_files`]). In PHP it is a file of `vendor/` on the disk, so it
//! has a `realpath()`: its name without `.` and `..`.
//!
//! Upstream: none

pub mod phar;

use std::fmt::Display;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::{fs, io};

use php2rs_compatibility_tools::embedded_files;
use php2rs_compatibility_tools::value::Thrown;

/// `is_file($path)`.
pub fn is_file(path: &str) -> bool {
    if path.starts_with(phar::SCHEME) {
        return phar::split(path).is_some_and(|path| phar::is_file(&path));
    }
    if embedded_files::is_embedded(path.as_bytes()) {
        return embedded_files::is_file(path.as_bytes());
    }
    !path.is_empty() && Path::new(path).is_file()
}

/// `is_dir($path)`.
pub fn is_dir(path: &str) -> bool {
    if path.starts_with(phar::SCHEME) {
        return phar::split(path).is_some_and(|path| phar::is_dir(&path));
    }
    if embedded_files::is_embedded(path.as_bytes()) {
        return embedded_files::is_dir(path.as_bytes());
    }
    !path.is_empty() && Path::new(path).is_dir()
}

/// `file_get_contents($path)` of a mapping file.
///
/// # Errors
///
/// The file does not exist or cannot be read.
pub fn read(path: &str) -> io::Result<Vec<u8>> {
    if embedded_files::is_embedded(path.as_bytes()) {
        return embedded_files::read(path.as_bytes())
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound));
    }
    fs::read(path)
}

/// `realpath($path)`: `None` for `false`.
pub fn realpath(path: &str) -> Option<String> {
    if path.is_empty() || path.starts_with(phar::SCHEME) {
        return None;
    }
    if embedded_files::is_embedded(path.as_bytes()) {
        return (is_file(path) || is_dir(path)).then(|| embedded_files::resolve(path));
    }
    let canonical = fs::canonicalize(path).ok()?;
    Some(display(&strip_verbatim(canonical)))
}

/// Windows' `canonicalize()` gives `\\?\C:\...`; PHP's `realpath()` gives
/// `C:\...`.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest.to_owned()),
        _ => path,
    }
}

/// A path as a PHP string.
pub fn display(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// `basename($name, $suffix)` of a file name: the suffix is removed when
/// the name ends with it and is longer than it.
pub fn basename_without<'a>(name: &'a str, suffix: &str) -> &'a str {
    if !suffix.is_empty()
        && name.len() > suffix.len()
        && let Some(stripped) = name.strip_suffix(suffix)
    {
        return stripped;
    }
    name
}

/// A file found under a directory.
#[derive(Debug, Clone)]
pub struct FoundFile {
    /// `getPathname()`: the directory's path, the separator and the name.
    pub pathname: String,
    /// `getPath()`: the directory the file is in.
    pub path: String,
    /// `getBasename()`.
    pub basename: String,
}

/// The files under `dir`, recursively, as `RecursiveIteratorIterator`
/// with `LEAVES_ONLY` lists them.
pub fn walk(dir: &str) -> Result<Vec<FoundFile>, Thrown> {
    let trimmed = dir.trim_end_matches(['/', MAIN_SEPARATOR]);
    let root = if trimmed.is_empty() { dir } else { trimmed };
    if root.starts_with(phar::SCHEME) {
        return walk_phar(root);
    }
    if embedded_files::is_embedded(root.as_bytes()) {
        return walk_embedded(root);
    }
    let mut found = Vec::new();
    walk_into(Path::new(root), &mut found)?;
    Ok(found)
}

/// `$file->getBasename(null)`, which `strict_types` refuses.
pub(crate) fn null_suffix() -> Thrown {
    Thrown::new(
        "TypeError",
        "SplFileInfo::getBasename(): Argument #1 ($suffix) must be of type string, null given",
        0,
    )
}

fn failed_to_open(dir: &str, error: impl Display) -> Thrown {
    Thrown::new(
        "UnexpectedValueException",
        format!(
            "RecursiveDirectoryIterator::__construct({dir}): Failed to open directory: {error}"
        ),
        0,
    )
}

/// [`walk`] over a directory inside a Phar archive: the pathnames are the
/// directory's `phar://` path, `/` and the entry's path below it.
fn walk_phar(root: &str) -> Result<Vec<FoundFile>, Thrown> {
    let Some(dir) = phar::split(root).filter(phar::is_dir) else {
        return Err(failed_to_open(root, "operation failed"));
    };
    let names = phar::files_under(&dir).map_err(|error| failed_to_open(root, error))?;
    Ok(names.iter().map(|name| found_below(root, name)).collect())
}

/// [`walk`] over a directory of the files that are compiled into the
/// program.
fn walk_embedded(root: &str) -> Result<Vec<FoundFile>, Thrown> {
    let names = embedded_files::files_below(root.as_bytes())
        .ok_or_else(|| failed_to_open(root, "operation failed"))?;
    Ok(names
        .iter()
        .map(|name| found_below(root, &String::from_utf8_lossy(name)))
        .collect())
}

/// The file `name` (a path with `/`) below the directory `root`.
fn found_below(root: &str, name: &str) -> FoundFile {
    let (sub, basename) = name.rsplit_once('/').unwrap_or(("", name));
    let path = if sub.is_empty() {
        root.to_owned()
    } else {
        format!("{root}/{sub}")
    };
    FoundFile {
        pathname: format!("{path}/{basename}"),
        path,
        basename: basename.to_owned(),
    }
}

fn walk_into(dir: &Path, found: &mut Vec<FoundFile>) -> Result<(), Thrown> {
    let entries = fs::read_dir(dir).map_err(|error| failed_to_open(&display(dir), error))?;
    for entry in entries {
        let Ok(entry) = entry else {
            continue;
        };
        let path = entry.path();
        let is_real_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        if is_real_dir {
            walk_into(&path, found)?;
            continue;
        }
        found.push(FoundFile {
            pathname: display(&path),
            path: display(dir),
            basename: entry.file_name().to_string_lossy().into_owned(),
        });
    }
    Ok(())
}
