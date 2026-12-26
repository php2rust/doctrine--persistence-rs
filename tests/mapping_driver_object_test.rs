//! A `MappingDriverChain` as a PHP object: PHP code adds drivers to it.
//!
//! Upstream: none

use std::sync::Arc;

use common::MockMappingDriver;
use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_persistence::mapping::driver::{MappingDriver, MappingDriverObject};

use crate::common;

const INTERFACE: &str = "Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver";

fn driver(class: &str, transient: bool) -> Value {
    let driver: Arc<dyn MappingDriver> = Arc::new(MockMappingDriver {
        is_transient: Some(Box::new(move |_| transient)),
        ..MockMappingDriver::default()
    });
    MappingDriverObject::value(class, &[INTERFACE], driver)
}

fn call(chain: &Value, method: &str, arguments: &[Value]) -> Result<Value, String> {
    chain
        .as_object()
        .unwrap()
        .call_method(method, arguments)
        .unwrap()
        .map_err(|e| e.message.to_string_lossy().into_owned())
}

#[test]
fn a_chain_takes_the_drivers_of_any_package() {
    let chain = MappingDriverObject::chain();
    call(
        &chain,
        "addDriver",
        &[driver("OrmDriver", true), "App\\Entity".into()],
    )
    .unwrap();
    call(
        &chain,
        "addDriver",
        &[driver("OdmDriver", false), "App\\Document".into()],
    )
    .unwrap();
    call(&chain, "setDefaultDriver", &[driver("Default", false)]).unwrap();

    let inner = MappingDriverObject::of(&chain).unwrap();
    assert!(inner.is_transient("App\\Entity\\Post").unwrap());
    assert!(!inner.is_transient("App\\Document\\Post").unwrap());
    assert!(!inner.is_transient("Other\\Post").unwrap());
    assert!(chain.as_object().unwrap().instance_of(INTERFACE));
}

#[test]
fn a_chain_refuses_other_values() {
    let chain = MappingDriverObject::chain();
    assert_eq!(
        "Doctrine\\Persistence\\Mapping\\Driver\\MappingDriverChain::addDriver(): Argument #1 ($nestedDriver) must be of type Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver, string given",
        call(&chain, "addDriver", &["driver".into(), "App".into()]).unwrap_err()
    );
    assert_eq!(
        "Doctrine\\Persistence\\Mapping\\Driver\\MappingDriverChain::addDriver(): Argument #2 ($namespace) must be of type string, int given",
        call(&chain, "addDriver", &[driver("Driver", true), 1.into()]).unwrap_err()
    );
    assert_eq!(
        "Doctrine\\Persistence\\Mapping\\Driver\\MappingDriverChain::setDefaultDriver(): Argument #1 ($driver) must be of type Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver, null given",
        call(&chain, "setDefaultDriver", &[Value::Null]).unwrap_err()
    );
}
