//! Port of tests/Mapping/PHPDriverTest.php at doctrine/persistence
//! d8293831c5b99449b2f63eb1e1bbdc202118daa6, over a copy of the fixture
//! files in `tests/data/Mapping/_files`. What including each fixture file
//! does is declared with `register_mapping_file()`: the file's code, as a
//! converted program has it.
//!
//! Upstream: doctrine/persistence tests/Mapping/PHPDriverTest.php

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers; a panic is a test failure"
)]
#![allow(
    clippy::doc_markdown,
    clippy::disallowed_names,
    reason = "upstream's test, class and field names"
)]
#![allow(non_snake_case)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Once};
use std::{env, fs};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_doctrine_persistence::deprecations;
use php2rs_doctrine_persistence::mapping::ClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::{
    Included, MappingDriver, NOT_RETURNING_A_CLOSURE, PHPDriver, register_mapping_file,
};

use crate::common::{StubClassMetadata, assert_thrown, mapping_dir};

const NS: &str = "Doctrine\\Tests\\Persistence\\Mapping\\";

fn files_dir() -> String {
    format!("{}/_files", mapping_dir())
}

fn fixture(class: &str) -> String {
    format!("{}/{}.php", files_dir(), class.replace('\\', "."))
}

/// `$metadata->method()` on `null`.
fn on_null(method: &str) -> Thrown {
    Thrown::new(
        "Error",
        format!("Call to a member function {method}() on null"),
        0,
    )
}

/// Includes of `PHPTestEntityPlain.php`, a port-only fixture (below).
static PLAIN_INCLUDES: AtomicUsize = AtomicUsize::new(0);

fn register_fixtures() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // $metadata->getFieldNames();
        register_mapping_file(
            &fixture(&format!("{NS}PHPTestEntity")),
            Arc::new(|metadata: Option<&dyn ClassMetadata>| {
                let metadata = metadata.ok_or_else(|| on_null("getFieldNames"))?;
                metadata.get_field_names();
                Ok(Included::Value(Value::Int(1)))
            }),
        );
        // assert($metadata instanceof ClassMetadata);
        // $metadata->getFieldNames();
        register_mapping_file(
            &fixture(&format!("{NS}PHPTestEntityAssert")),
            Arc::new(|metadata: Option<&dyn ClassMetadata>| {
                let metadata = metadata.ok_or_else(|| {
                    Thrown::new(
                        "AssertionError",
                        "assert($metadata instanceof ClassMetadata)",
                        0,
                    )
                })?;
                metadata.get_field_names();
                Ok(Included::Value(Value::Int(1)))
            }),
        );
        // return static function (ClassMetadata $metadata): void {
        //     $metadata->getFieldNames();
        // };
        register_mapping_file(
            &fixture(&format!("{NS}PHPTestEntityClosure")),
            Arc::new(|_: Option<&dyn ClassMetadata>| {
                Ok(Included::Closure(Arc::new(
                    |metadata: &dyn ClassMetadata| {
                        metadata.get_field_names();
                        Ok(())
                    },
                )))
            }),
        );
        // return function (): void {
        //     $this->setGlobalBasename('global-mapping');
        // };
        register_mapping_file(
            &fixture(&format!("{NS}PHPTestIncorrectUseThis")),
            Arc::new(|_: Option<&dyn ClassMetadata>| {
                Ok(Included::Closure(Arc::new(|_: &dyn ClassMetadata| {
                    Err(Thrown::new(
                        "Error",
                        "Using $this when not in object context",
                        0,
                    ))
                })))
            }),
        );
        // return static function (ClassMetadata $metadata): void {
        //     $metadata->isIdentifier(static::class);
        // };
        register_mapping_file(
            &fixture(&format!("{NS}PHPTestIncorrectUseStatic")),
            Arc::new(|_: Option<&dyn ClassMetadata>| {
                Ok(Included::Closure(Arc::new(|_: &dyn ClassMetadata| {
                    Err(Thrown::new(
                        "Error",
                        "Cannot use \"static\" in the global scope",
                        0,
                    ))
                })))
            }),
        );
    });
}

/// `#[TestWith([PHPTestEntity::class])]`, `#[TestWith([PHPTestEntityAssert::class])]`.
#[test]
fn testLoadMetadata() {
    register_fixtures();
    for class_name in [
        format!("{NS}PHPTestEntity"),
        format!("{NS}PHPTestEntityAssert"),
    ] {
        let metadata = StubClassMetadata::new();
        let driver = PHPDriver::new(vec![files_dir()]);

        // $this->expectDeprecationWithIdentifier('https://github.com/doctrine/persistence/pull/450');
        deprecations::enable_tracking_deprecations();
        let before = deprecations::count(NOT_RETURNING_A_CLOSURE);
        driver
            .load_metadata_for_class(&class_name, &*metadata)
            .unwrap();
        assert_eq!(deprecations::count(NOT_RETURNING_A_CLOSURE), before + 1);
        deprecations::disable();

        // $metadata->expects(self::once())->method('getFieldNames')
        assert_eq!(metadata.get_field_names_calls.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn testLoadMetadataWithClosure() {
    register_fixtures();
    let metadata = StubClassMetadata::new();

    let driver = PHPDriver::new(vec![files_dir()]);
    deprecations::enable_tracking_deprecations();
    driver
        .load_metadata_for_class(&format!("{NS}PHPTestEntityClosure"), &*metadata)
        .unwrap();
    assert_eq!(deprecations::count(NOT_RETURNING_A_CLOSURE), 0);
    deprecations::disable();

    assert_eq!(metadata.get_field_names_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn testLoadMetadataClosureNotBoundToObject() {
    register_fixtures();
    let metadata = StubClassMetadata::new();
    let driver = PHPDriver::new(vec![files_dir()]);

    assert_thrown(
        driver.load_metadata_for_class(&format!("{NS}PHPTestIncorrectUseThis"), &*metadata),
        "Error",
        "Using $this when not in object context",
    );
}

#[test]
fn testLoadMetadataClosureNotBoundToClass() {
    register_fixtures();
    let metadata = StubClassMetadata::new();
    let driver = PHPDriver::new(vec![files_dir()]);

    assert_thrown(
        driver.load_metadata_for_class(&format!("{NS}PHPTestIncorrectUseStatic"), &*metadata),
        "Error",
        "Cannot use \"static\" in the global scope",
    );
}

// The port's own tests: what `loadMappingFile()` does with what the first
// include throws or returns, read from PHPDriver.php.

/// A temporary mapping directory with one file for `class`.
fn temp_mapping(name: &str, class: &str) -> (String, String) {
    let dir = env::temp_dir().join(format!("php2rust-php-driver-{name}"));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{}.php", class.replace('\\', ".")));
    fs::write(&file, "<?php\n").unwrap();
    (
        dir.to_string_lossy().into_owned(),
        file.to_string_lossy().into_owned(),
    )
}

#[test]
fn a_compile_error_from_the_file_is_rethrown() {
    let (dir, file) = temp_mapping("compile", "App\\Compile");
    register_mapping_file(
        &file,
        Arc::new(|_: Option<&dyn ClassMetadata>| {
            Err(Thrown::new(
                "ParseError",
                "syntax error, unexpected end of file",
                0,
            ))
        }),
    );
    let metadata = StubClassMetadata::new();
    deprecations::enable_tracking_deprecations();
    assert_thrown(
        PHPDriver::new(vec![dir]).load_metadata_for_class("App\\Compile", &*metadata),
        "ParseError",
        "syntax error",
    );
    assert_eq!(deprecations::count(NOT_RETURNING_A_CLOSURE), 0);
    deprecations::disable();
}

#[test]
fn an_exception_from_the_file_is_not_a_fallback() {
    let (dir, file) = temp_mapping("exception", "App\\Throws");
    register_mapping_file(
        &file,
        Arc::new(|_: Option<&dyn ClassMetadata>| {
            Err(Thrown::new("RuntimeException", "from the mapping file", 0))
        }),
    );
    let metadata = StubClassMetadata::new();
    assert_thrown(
        PHPDriver::new(vec![dir]).load_metadata_for_class("App\\Throws", &*metadata),
        "RuntimeException",
        "from the mapping file",
    );
}

#[test]
fn a_file_that_returns_no_closure_is_included_twice() {
    let (dir, file) = temp_mapping("plain", "App\\Plain");
    register_mapping_file(
        &file,
        Arc::new(|_: Option<&dyn ClassMetadata>| {
            PLAIN_INCLUDES.fetch_add(1, Ordering::SeqCst);
            Ok(Included::Value(Value::Int(1)))
        }),
    );
    let metadata = StubClassMetadata::new();
    PHPDriver::new(vec![dir])
        .load_metadata_for_class("App\\Plain", &*metadata)
        .unwrap();
    assert_eq!(PLAIN_INCLUDES.load(Ordering::SeqCst), 2);
}

#[test]
fn the_driver_uses_the_php_extension() {
    register_fixtures();
    let driver = PHPDriver::new(vec![files_dir()]);
    assert_eq!(
        driver.get_locator().get_file_extension().as_deref(),
        Some(".php")
    );
    assert!(!driver.is_transient(&format!("{NS}PHPTestEntity")).unwrap());
}
