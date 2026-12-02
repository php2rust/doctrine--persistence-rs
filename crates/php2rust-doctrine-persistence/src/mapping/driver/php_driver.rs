//! The `PHPDriver` includes php files which just populate
//! `ClassMetadataInfo` instances with plain PHP code.
//!
//! A Rust program runs no PHP files. What including a mapping file does is
//! declared once per file with [`register_mapping_file`]: a function of the
//! `$metadata` variable in the file's scope (`None` for `null`) that gives
//! what `include` returns, a closure ([`Included::Closure`]) or any other
//! value ([`Included::Value`]; `1` for a file without `return`). The
//! function throws what the file's code throws.
//!
//! Upstream: doctrine/persistence src/Mapping/Driver/PHPDriver.php

use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{Arc, LazyLock, RwLock};

use php_value::{Thrown, Value};

use crate::deprecations;
use crate::mapping::ClassMetadata;
use crate::mapping::driver::{FileDriver, FileDriverImpl, FileDriverLocator, MappingDriver, files};
use crate::php_reflection::thrown_is_a;
use crate::poison::IgnorePoison;

/// A closure a mapping file returns: `static function (ClassMetadata
/// $metadata): void { ... }`.
pub type MappingClosure = Arc<dyn Fn(&dyn ClassMetadata) -> Result<(), Thrown> + Send + Sync>;

/// `include $file` of a mapping file, with `$metadata` in scope (`None`
/// for `null`).
pub type MappingFile =
    Arc<dyn Fn(Option<&dyn ClassMetadata>) -> Result<Included, Thrown> + Send + Sync>;

/// What `include` of a mapping file returns.
#[derive(Clone)]
pub enum Included {
    /// A `Closure`.
    Closure(MappingClosure),
    /// Any other value (`1` when the file has no `return`).
    Value(Value),
}

static FILES: LazyLock<RwLock<HashMap<String, MappingFile>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Declares what including the mapping file at `path` does. The file is
/// found by its `realpath()`, so it must exist. A file that is declared
/// already stays as it is; the result says whether this declared it.
pub fn register_mapping_file(path: &str, file: MappingFile) -> bool {
    let Some(real) = files::realpath(path) else {
        return false;
    };
    let mut table = FILES.write().ignore_poison();
    if table.contains_key(&real) {
        return false;
    }
    table.insert(real, file);
    true
}

/// `include $file`, with `$metadata` in scope.
fn include(file: &str, metadata: Option<&dyn ClassMetadata>) -> Result<Included, Thrown> {
    let registered = files::realpath(file).and_then(|real| {
        FILES
            .read()
            .ignore_poison()
            .get(&real)
            .cloned()
    });
    match registered {
        Some(include) => include(metadata),
        // The port's text: PHP would run the file's code.
        None => Err(Thrown::new(
            "LogicException",
            format!("The PHP mapping file {file} is not registered (register_mapping_file())"),
            0,
        )),
    }
}

/// The link of the deprecation of mapping files that do not return a
/// closure.
pub const NOT_RETURNING_A_CLOSURE: &str = "https://github.com/doctrine/persistence/pull/450";

/// The abstract methods `PHPDriver` implements for its `FileDriver`.
pub struct PHPDriverFiles;

impl PHPDriverFiles {
    fn load_mapping_file_with(
        file: &str,
        metadata: &dyn ClassMetadata,
    ) -> Result<Vec<(String, ())>, Thrown> {
        // Closure::bind(static fn ($file) => ($metadata = null, include $file), null, null)
        let callback = match include(file, None) {
            Ok(included) => Some(included),
            Err(e) if thrown_is_a(&e, "CompileError") => return Err(e),
            // Calling any method on $metadata=null will raise an Error
            // Falling back to legacy behavior of expecting $metadata to be populated
            Err(e) if thrown_is_a(&e, "Error") => None,
            Err(e) => return Err(e),
        };

        if let Some(Included::Closure(callback)) = callback {
            callback(metadata)?;

            return Ok(vec![(metadata.get_name(), ())]);
        }

        deprecations::trigger(NOT_RETURNING_A_CLOSURE, || {
            "Not returning a Closure from a PHP mapping file is deprecated".to_owned()
        });

        include(file, Some(metadata))?;

        Ok(vec![(metadata.get_name(), ())])
    }
}

impl FileDriverImpl for PHPDriverFiles {
    /// The metadata is the one `loadMetadataForClass()` is given; the
    /// driver keeps none between calls.
    type Element = ();

    /// `loadMappingFile()` outside `loadMetadataForClass()` (through
    /// `getElement()` or a global basename): PHP reads the metadata of the
    /// last `loadMetadataForClass()` call, or throws this `Error` before
    /// the first one. The port has no metadata to read and always throws.
    fn load_mapping_file(&self, _file: &str) -> Result<Vec<(String, ())>, Thrown> {
        Err(Thrown::new(
            "Error",
            format!(
                "Typed property {}::$metadata must not be accessed before initialization",
                PHPDriver::CLASS
            ),
            0,
        ))
    }

    fn load_metadata_for_class(
        &self,
        driver: &FileDriver<Self>,
        class_name: &str,
        metadata: &dyn ClassMetadata,
    ) -> Result<(), Thrown> {
        let file = driver.get_locator().find_mapping_file(class_name)?;
        Self::load_mapping_file_with(&file, metadata).map(|_| ())
    }
}

/// `Doctrine\Persistence\Mapping\Driver\PHPDriver` (`final` since 4.2). It
/// is a `FileDriver` (`Deref`) with the `.php` file extension.
pub struct PHPDriver {
    file_driver: FileDriver<PHPDriverFiles>,
}

impl PHPDriver {
    /// The PHP class name.
    pub const CLASS: &str = "Doctrine\\Persistence\\Mapping\\Driver\\PHPDriver";

    /// `new PHPDriver(string|array|FileLocator $locator)`.
    pub fn new(locator: impl Into<FileDriverLocator>) -> Self {
        Self {
            file_driver: FileDriver::new(PHPDriverFiles, locator, Some(".php")),
        }
    }
}

impl Deref for PHPDriver {
    type Target = FileDriver<PHPDriverFiles>;

    fn deref(&self) -> &Self::Target {
        &self.file_driver
    }
}

impl MappingDriver for PHPDriver {
    fn load_metadata_for_class(
        &self,
        class_name: &str,
        metadata: &dyn ClassMetadata,
    ) -> Result<(), Thrown> {
        self.file_driver
            .load_metadata_for_class(class_name, metadata)
    }

    fn get_all_class_names(&self) -> Result<Vec<String>, Thrown> {
        self.file_driver.get_all_class_names()
    }

    fn is_transient(&self, class_name: &str) -> Result<bool, Thrown> {
        self.file_driver.is_transient(class_name)
    }
}
