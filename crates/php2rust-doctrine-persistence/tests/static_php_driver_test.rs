//! Port of tests/Mapping/StaticPHPDriverTest.php at doctrine/persistence
//! d8293831c5b99449b2f63eb1e1bbdc202118daa6, over a copy of the fixture
//! files in `tests/data/Mapping`. `Entity::loadMetadata()` is the
//! fixture class's `ClassInfo::load_metadata`.
//!
//! Upstream: doctrine/persistence tests/Mapping/StaticPHPDriverTest.php

use std::sync::Arc;
use std::sync::atomic::Ordering;

use common::{ENTITY, StubClassMetadata, mapping_dir};
use php2rust_doctrine_persistence::mapping::driver::{
    ClassNames, MappingDriver, StaticPHPDriver, StaticPHPDriverPaths,
};
use php2rust_doctrine_persistence::php_reflection::{self, MethodInfo};

/// `ReflectionClass::getMethods(IS_PUBLIC)` reads the class table, where
/// `StaticPHPDriver` is declared with the methods PHP's class has. The
/// Rust type matches it: `new()` and the `MappingDriver` methods are its
/// only public items.
#[test]
fn testPublicApi() {
    let info = php_reflection::class_info(StaticPHPDriver::CLASS).unwrap();
    let mut public_methods: Vec<&str> = info
        .methods()
        .iter()
        .filter(|m| m.is_public())
        .map(MethodInfo::name)
        .collect();
    public_methods.sort_unstable();

    assert_eq!(
        vec![
            "__construct",
            "getAllClassNames",
            "isTransient",
            "loadMetadataForClass",
        ],
        public_methods
    );
}

use crate::common;

#[test]
fn testLoadMetadata() {
    common::register_fixtures();
    let metadata = StubClassMetadata::new();

    let driver = StaticPHPDriver::new(StaticPHPDriverPaths::Paths(Vec::new()));
    driver.load_metadata_for_class(ENTITY, &*metadata).unwrap();

    // $metadata->expects(self::once())->method('getFieldNames')
    assert_eq!(metadata.get_field_names_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn testGetAllClassNames() {
    common::register_fixtures();
    let driver = StaticPHPDriver::new(StaticPHPDriverPaths::Paths(vec![format!(
        "{}/_files/colocated/",
        mapping_dir()
    )]));
    let class_names = driver.get_all_class_names().unwrap();

    assert!(class_names.iter().any(|c| c == ENTITY));
}

#[test]
fn testGetAllClassesNamesWithClassLocator() {
    common::register_fixtures();
    let driver = StaticPHPDriver::new(StaticPHPDriverPaths::Locator(Arc::new(ClassNames::new([
        ENTITY,
    ]))));
    let class_names = driver.get_all_class_names().unwrap();

    assert_eq!(vec![ENTITY.to_owned()], class_names);
}
