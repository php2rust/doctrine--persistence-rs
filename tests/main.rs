//! The integration tests, built as one binary: one link instead of one per
//! file. Each `tests/*.rs` file is a module; the shared helpers are
//! compiled once here.
//!
//! Upstream: none

#![allow(
    clippy::disallowed_names,
    clippy::doc_markdown,
    clippy::expect_used,
    clippy::unwrap_used,
    non_snake_case,
    reason = "test code; a panic is a test failure"
)]

mod common;

mod abstract_class_metadata_factory_test;
mod class_info_test;
mod class_metadata_factory_test;
mod class_names_test;
mod colocated_mapping_driver_test;
mod default_file_locator_test;
mod driver_chain_test;
mod embedded_mapping_files_test;
mod enum_reflection_property_test;
mod event_objects_test;
mod file_class_locator_test;
mod file_driver_test;
mod manager_registry_test;
mod mapping_driver_object_test;
mod mapping_vectors;
mod object_manager_decorator_test;
mod object_manager_into_any_test;
mod persistence_vectors;
mod php_driver_test;
mod pre_update_event_args_test;
mod runtime_reflection_property_test;
mod runtime_reflection_service_test;
mod static_php_driver_test;
mod symfony_file_locator_test;
mod typed_no_default_reflection_property_test;
