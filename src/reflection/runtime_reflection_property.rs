//! PHP Runtime Reflection Property.
//!
//! Avoids triggering lazy loading if the provided object is a
//! [`Proxy`](crate::Proxy).
//!
//! PHP reads the value from the `(array)` cast of the object, which never
//! runs `__get()` or hooks: here it is the raw value of the registered
//! class (`php_reflection::ReflectionObject`), and `null` when the
//! property is not initialized.
//!
//! Upstream: doctrine/persistence src/Reflection/RuntimeReflectionProperty.php

use php2rs_compatibility_tools::value::{PhpObject, Thrown, Value};

use crate::php_reflection::{self, PropertyAccessor, ReflectionProperty};

/// `Doctrine\Persistence\Reflection\RuntimeReflectionProperty`: reads and
/// writes a property without the initialization of a proxy.
#[derive(Debug, Clone)]
pub struct RuntimeReflectionProperty {
    property: ReflectionProperty,
    /// The `(array)` key of a private property has the class name as it was
    /// given: with another case, PHP finds no value.
    is_key_known: bool,
}

impl RuntimeReflectionProperty {
    /// The PHP class name.
    pub const CLASS: &str = "Doctrine\\Persistence\\Reflection\\RuntimeReflectionProperty";

    /// `new RuntimeReflectionProperty($class, $name)`: the
    /// `ReflectionException` when there is no such property.
    pub fn new(class: &str, name: &str) -> Result<Self, Thrown> {
        let property = ReflectionProperty::new(class, name)?;
        let is_key_known =
            !property.is_private() || class.trim_start_matches('\\') == property.class();
        Ok(Self {
            property,
            is_key_known,
        })
    }

    /// The parent class.
    pub const fn reflection_property(&self) -> &ReflectionProperty {
        &self.property
    }

    /// `getValue($object)`.
    pub fn get_value(&self, object: &dyn PhpObject) -> Value {
        if !self.is_key_known {
            return Value::Null;
        }
        match php_reflection::read_property(object, self.property.get_name()) {
            Some(Ok(value)) => value,
            _ => Value::Null,
        }
    }

    /// `setValue($object, $value)`: on a proxy that is not initialized,
    /// with `__setInitialized()` around the write (and no write when the
    /// proxy has no such method). As in PHP, a write that fails leaves the
    /// proxy marked as initialized.
    pub fn set_value(&self, object: &dyn PhpObject, value: Value) -> Result<(), Thrown> {
        let Some(proxy) = php_reflection::as_proxy(object).filter(|p| !p.is_initialized()) else {
            return self.property.set_value(object, value);
        };

        if proxy.set_initialized(true).is_none() {
            return Ok(());
        }

        self.property.set_value(object, value)?;
        proxy.set_initialized(false);
        Ok(())
    }
}

impl PropertyAccessor for RuntimeReflectionProperty {
    fn reflection(&self) -> &ReflectionProperty {
        &self.property
    }

    fn get_value(&self, object: &dyn PhpObject) -> Result<Value, Thrown> {
        Ok(Self::get_value(self, object))
    }

    fn set_value(&self, object: &dyn PhpObject, value: Value) -> Result<(), Thrown> {
        Self::set_value(self, object, value)
    }

    fn as_runtime_reflection_property(&self) -> Option<&RuntimeReflectionProperty> {
        Some(self)
    }
}
