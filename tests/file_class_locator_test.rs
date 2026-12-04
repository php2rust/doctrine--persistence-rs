//! Port of tests/Mapping/Driver/FileClassLocatorTest.php at
//! doctrine/persistence d8293831c5b99449b2f63eb1e1bbdc202118daa6, over a
//! copy of the fixture files in `tests/data/Mapping` (`__DIR__ . '/..'`
//! is that directory). The fixture classes are declared with their files
//! (`ClassInfo::file`), which PHP learns by including them.
//!
//! Upstream: doctrine/persistence tests/Mapping/Driver/FileClassLocatorTest.php

use std::fs;
use std::path::{Path, PathBuf};

use common::{ENTITY, ENTITY_FIXTURE, FOO, TEST_CLASS, assert_thrown, mapping_dir};
use php2rust_doctrine_persistence::mapping::driver::{ClassLocator, FileClassLocator};
use php2rust_doctrine_persistence::mapping::mapping_exception;
use php2rust_doctrine_persistence::php_reflection::{ClassInfo, register_class};

use crate::common;

fn colocated() -> String {
    common::register_fixtures();
    format!("{}/_files/colocated", mapping_dir())
}

fn sorted(mut list: Vec<String>) -> Vec<String> {
    list.sort();
    list
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn testGetClassNames() {
    let dir = colocated();
    let locator = FileClassLocator::new([
        PathBuf::from(format!("{dir}/Entity.php")),
        PathBuf::from(format!("{dir}/EntityFixture.php")),
    ]);

    let classes = sorted(locator.get_class_names().unwrap());

    assert_eq!(names(&[ENTITY, ENTITY_FIXTURE]), classes);
}

#[test]
fn testGetClassNamesWithEmptyIterator() {
    common::register_fixtures();
    let locator = FileClassLocator::new(Vec::<PathBuf>::new());
    assert_eq!(locator.get_class_names().unwrap(), [] as [String; 0]);
}

#[test]
fn testCreateFromDirectory() {
    let locator = FileClassLocator::create_from_directories(&[colocated()], &[], ".php").unwrap();

    let classes = sorted(locator.get_class_names().unwrap());

    assert_eq!(names(&[ENTITY, ENTITY_FIXTURE, TEST_CLASS]), classes);
}

#[test]
fn testCreateFromDirectoryWithExtension() {
    let locator = FileClassLocator::create_from_directories(&[colocated()], &[], ".mphp").unwrap();

    let classes = sorted(locator.get_class_names().unwrap());

    assert_eq!(names(&[FOO]), classes);
}

#[test]
fn testCreateFromDirectoryWithNonExistentDirectory() {
    assert_thrown(
        FileClassLocator::create_from_directories(
            &["/non/existent/directory".to_owned()],
            &[],
            ".php",
        ),
        mapping_exception::CLASS,
        "File mapping drivers must have a valid directory path, however the given path [/non/existent/directory] seems to be incorrect!",
    );
}

#[test]
fn testCreateFromEmptyDirectory() {
    common::register_fixtures();
    let locator = FileClassLocator::create_from_directories(
        &[format!("{}/_files/Bar", mapping_dir())],
        &[],
        ".php",
    )
    .unwrap();

    assert_eq!(locator.get_class_names().unwrap(), [] as [String; 0]);
}

#[test]
fn testCreateFromDirectoryIterator() {
    let dir = colocated();
    // new DirectoryIterator($dir): the dot entries, then the directory's entries.
    let mut files = vec![
        PathBuf::from(format!("{dir}/.")),
        PathBuf::from(format!("{dir}/..")),
    ];
    files.extend(
        fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path()),
    );
    let locator = FileClassLocator::new(files);

    let classes = sorted(locator.get_class_names().unwrap());

    assert_eq!(names(&[ENTITY, ENTITY_FIXTURE, FOO, TEST_CLASS]), classes);
}

/// `Finder::create()->in($dir)->name('*.php')->notName('Test*')`: the
/// finder's files are walked here, recursively, with its filters.
#[test]
fn testCreateFromSymfonyFinder() {
    fn find(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                find(&path, out);
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if Path::new(&name).extension().is_some_and(|ext| ext == "php")
                && !name.starts_with("Test")
            {
                out.push(path);
            }
        }
    }

    let dir = colocated();
    let mut finder = Vec::new();
    find(Path::new(&dir), &mut finder);

    let locator = FileClassLocator::new(finder);

    let classes = sorted(locator.get_class_names().unwrap());

    assert_eq!(names(&[ENTITY, ENTITY_FIXTURE]), classes);
}

/// `new Phar($pharFile)`, `addFromString()` for each entry and
/// `stopBuffering()`, in the layout of PHP's manual ("Phar File Format"):
/// a stub that only halts the compiler, the manifest and the uncompressed
/// contents. PHP also appends a SHA-256 signature, which the reader does
/// not check, so none is written.
fn write_phar(file: &str, entries: &[(&str, &str)]) {
    fn u32_le(out: &mut Vec<u8>, n: usize) {
        out.extend_from_slice(&u32::try_from(n).unwrap().to_le_bytes());
    }

    let mut manifest = Vec::new();
    u32_le(&mut manifest, entries.len());
    manifest.extend_from_slice(&[0x11, 0x00]); // API version 1.1.0
    u32_le(&mut manifest, 0); // global flags
    u32_le(&mut manifest, 0); // alias
    u32_le(&mut manifest, 0); // metadata
    for (name, contents) in entries {
        u32_le(&mut manifest, name.len());
        manifest.extend_from_slice(name.as_bytes());
        u32_le(&mut manifest, contents.len()); // uncompressed size
        u32_le(&mut manifest, 0); // time stamp
        u32_le(&mut manifest, contents.len()); // compressed size
        u32_le(&mut manifest, 0); // CRC32 (not checked)
        u32_le(&mut manifest, 0o666); // flags: permissions, no compression
        u32_le(&mut manifest, 0); // metadata
    }

    let mut out = b"<?php __HALT_COMPILER(); ?>".to_vec();
    u32_le(&mut out, manifest.len());
    out.extend_from_slice(&manifest);
    for (_, contents) in entries {
        out.extend_from_slice(contents.as_bytes());
    }
    fs::write(file, out).unwrap();
}

/// `unlink($pharFile)`, also when an assertion fails first.
struct Unlink(String);

impl Drop for Unlink {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// `phar.readonly` is a php.ini setting; a Rust program can always write
/// the archive, so the test is never skipped. Including the archive's
/// files declares their classes: here they are declared with those
/// `phar://` file names.
#[test]
fn testWithPharFiles() {
    common::register_fixtures();

    // Create a temporary Phar file with a PHP class
    let phar_file = format!("{}/_files/colocated.phar", mapping_dir());
    let _unlink = Unlink(phar_file.clone());
    let entries = [
        (
            "Entity.php",
            r"<?php namespace Doctrine\Phar; class Entity {}",
        ),
        (
            "EntityFixture.php",
            r"<?php namespace Doctrine\Phar; class EntityFixture {}",
        ),
        // Excludes directory
        (
            "Excluded/EntityExcluded.php",
            r"<?php namespace Doctrine\Phar\Excluded; class EntityExcluded {}",
        ),
        // Excluded file extension
        ("Foo.mphp", r"<?php namespace Doctrine\Phar; class Foo {}"),
    ];
    write_phar(&phar_file, &entries);
    for (file, class) in [
        ("Entity.php", r"Doctrine\Phar\Entity"),
        ("EntityFixture.php", r"Doctrine\Phar\EntityFixture"),
        (
            "Excluded/EntityExcluded.php",
            r"Doctrine\Phar\Excluded\EntityExcluded",
        ),
        ("Foo.mphp", r"Doctrine\Phar\Foo"),
    ] {
        register_class(ClassInfo::class(class).file(format!("phar://{phar_file}/{file}")));
    }

    let locator = FileClassLocator::create_from_directories(
        &[format!("phar://{phar_file}")],
        &[format!("phar://{phar_file}/Excluded")],
        ".php",
    )
    .unwrap();

    let classes = sorted(locator.get_class_names().unwrap());

    assert_eq!(
        names(&[r"Doctrine\Phar\Entity", r"Doctrine\Phar\EntityFixture"]),
        classes
    );
}
