//! Mapping files that are compiled into the program (`vendor://`), as a
//! converted application has those of its bundles.
//!
//! Upstream: none

use php2rs_compatibility_tools::embedded_files::embed;
use php2rs_doctrine_persistence::mapping::driver::{
    DefaultFileLocator, FileLocator, SymfonyFileLocator, files,
};

/// The mapping files of one bundle, with names of their own for each test.
fn bundle(name: &str) -> String {
    embed(&format!("acme/{name}/doctrine/Order.orm.xml"), b"<order/>");
    embed(
        &format!("acme/{name}/doctrine/Sub/Item.orm.xml"),
        b"<item/>",
    );
    embed(&format!("acme/{name}/doctrine/readme.txt"), b"");
    format!("vendor://acme/{name}/doctrine")
}

fn symfony_locator(directory: &str) -> SymfonyFileLocator {
    let prefixes = vec![(directory.to_owned(), "Acme\\Model".to_owned())];
    SymfonyFileLocator::new(prefixes, Some(".orm.xml"), ".").unwrap()
}

#[test]
fn symfony_locator_finds_the_file_of_a_class() {
    let directory = bundle("find");
    let locator = symfony_locator(&directory);
    assert_eq!(
        format!("{directory}/Order.orm.xml"),
        locator.find_mapping_file("Acme\\Model\\Order").unwrap()
    );
}

#[test]
fn symfony_locator_gives_all_classes() {
    let locator = symfony_locator(&bundle("all"));
    let mut names = locator.get_all_class_names("").unwrap();
    names.sort();
    assert_eq!(vec!["Acme\\Model\\Order", "Acme\\Model\\Sub\\Item"], names);
}

#[test]
fn default_locator_finds_the_file_of_a_class() {
    let directory = bundle("default");
    let locator = DefaultFileLocator::new(vec![directory.clone()], Some(".orm.xml"));
    assert_eq!(
        format!("{directory}/Order.orm.xml"),
        locator.find_mapping_file("Order").unwrap()
    );
}

#[test]
fn a_file_gives_its_contents() {
    let name = format!("{}/Order.orm.xml", bundle("read"));
    assert_eq!(b"<order/>".to_vec(), files::read(&name).unwrap());
}

#[test]
fn a_missing_file_cannot_be_read() {
    assert!(files::read("vendor://acme/none.orm.xml").is_err());
}

#[test]
fn a_real_path_has_no_dots() {
    let directory = bundle("realpath");
    assert_eq!(
        Some(directory.clone()),
        files::realpath(&format!("{directory}/Sub/../"))
    );
}

#[test]
fn a_missing_file_has_no_real_path() {
    assert_eq!(None, files::realpath("vendor://acme/none"));
}
