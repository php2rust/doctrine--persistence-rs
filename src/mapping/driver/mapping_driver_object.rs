//! [`MappingDriverObject`]: a mapping driver as a PHP object of its class.
//!
//! PHP passes the driver itself. Here a container (or other PHP code) that
//! holds [`Value`]s passes this object. `DoctrineBundle` and
//! `DoctrineMongoDBBundle` both use it, so a `MappingDriverChain` service
//! of one bundle takes the drivers of the other.
//!
//! Upstream: none

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::mapping::driver::{MappingDriver, MappingDriverChain};

/// `MappingDriver::class`.
const MAPPING_DRIVER: &str = "Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver";

/// `MappingDriverChain::class`.
const MAPPING_DRIVER_CHAIN: &str = "Doctrine\\Persistence\\Mapping\\Driver\\MappingDriverChain";

/// A method of a driver object: its name and what it does.
pub type MappingDriverMethod = (
    &'static str,
    fn(&dyn MappingDriver, &[Value]) -> Result<Value, Thrown>,
);

/// A mapping driver, as a PHP object of its class.
pub struct MappingDriverObject {
    class: String,
    interfaces: &'static [&'static str],
    driver: Arc<dyn MappingDriver>,
    methods: &'static [MappingDriverMethod],
}

impl fmt::Debug for MappingDriverObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MappingDriverObject")
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

impl MappingDriverObject {
    /// The driver of class `class` (which implements `interfaces`), as a
    /// value.
    pub fn value(
        class: impl Into<String>,
        interfaces: &'static [&'static str],
        driver: Arc<dyn MappingDriver>,
    ) -> Value {
        Self::with_methods(class, interfaces, driver, &[])
    }

    /// The driver, which PHP code can also call `methods` of.
    pub fn with_methods(
        class: impl Into<String>,
        interfaces: &'static [&'static str],
        driver: Arc<dyn MappingDriver>,
        methods: &'static [MappingDriverMethod],
    ) -> Value {
        Value::new_object(Self {
            class: class.into(),
            interfaces,
            driver,
            methods,
        })
    }

    /// `new MappingDriverChain()`, with its `addDriver()` and
    /// `setDefaultDriver()`.
    pub fn chain() -> Value {
        Self::with_methods(
            MAPPING_DRIVER_CHAIN,
            &[MAPPING_DRIVER],
            Arc::new(MappingDriverChain::new()),
            &[
                ("addDriver", add_driver),
                ("setDefaultDriver", set_default_driver),
            ],
        )
    }

    /// The driver a value of this kind holds.
    pub fn of(value: &Value) -> Option<Arc<dyn MappingDriver>> {
        let object = value.as_object()?.downcast_ref::<Self>()?;
        Some(Arc::clone(&object.driver))
    }
}

/// `$chain->addDriver($nestedDriver, $namespace)`.
fn add_driver(chain: &dyn MappingDriver, arguments: &[Value]) -> Result<Value, Thrown> {
    let driver = driver_argument(arguments, "addDriver", "nestedDriver")?;
    let namespace = match arguments.get(1) {
        Some(Value::String(namespace)) => namespace.to_string_lossy().into_owned(),
        other => {
            return Err(type_error("addDriver", 2, "namespace", "string", other));
        }
    };
    if let Some(chain) = chain.downcast_ref::<MappingDriverChain>() {
        chain.add_driver(driver, &namespace);
    }
    Ok(Value::Null)
}

/// `$chain->setDefaultDriver($driver)`.
fn set_default_driver(chain: &dyn MappingDriver, arguments: &[Value]) -> Result<Value, Thrown> {
    let driver = driver_argument(arguments, "setDefaultDriver", "driver")?;
    if let Some(chain) = chain.downcast_ref::<MappingDriverChain>() {
        chain.set_default_driver(driver);
    }
    Ok(Value::Null)
}

/// The first argument, a driver.
fn driver_argument(
    arguments: &[Value],
    method: &str,
    name: &str,
) -> Result<Arc<dyn MappingDriver>, Thrown> {
    let driver = arguments.first();
    driver
        .and_then(MappingDriverObject::of)
        .ok_or_else(|| type_error(method, 1, name, MAPPING_DRIVER, driver))
}

fn type_error(
    method: &str,
    position: usize,
    name: &str,
    type_name: &str,
    given: Option<&Value>,
) -> Thrown {
    let given = given.map_or_else(|| "null".into(), Value::debug_type);
    Thrown::new(
        "TypeError",
        format!(
            "{MAPPING_DRIVER_CHAIN}::{method}(): Argument #{position} (${name}) must be of type {type_name}, {given} given"
        ),
        0,
    )
}

impl PhpObject for MappingDriverObject {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    /// `instanceof`: its class, or one of its parents and interfaces.
    fn instance_of(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        self.class.eq_ignore_ascii_case(class)
            || self
                .interfaces
                .iter()
                .any(|i| i.eq_ignore_ascii_case(class))
    }

    fn methods(&self) -> Vec<String> {
        self.methods
            .iter()
            .map(|(name, _)| (*name).to_owned())
            .collect()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        self.methods
            .iter()
            .find(|(method, _)| method.eq_ignore_ascii_case(name))
            .map(|(_, f)| f(&*self.driver, arguments))
    }
}
