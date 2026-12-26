//! [`EventListenerObject`]: an event listener as a PHP object of its class.
//!
//! PHP passes the listener itself. Here a container that holds
//! [`Value`]s passes this object. `DoctrineBundle` and
//! `DoctrineMongoDBBundle` both use it, so the event manager of an
//! application with both takes the listeners of both.
//!
//! Upstream: none

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_event_manager::EventListener;

/// A method of a listener object: its name and what it does.
pub type EventListenerMethod = (
    &'static str,
    fn(&dyn EventListener, &[Value]) -> Result<Value, Thrown>,
);

/// An event listener, as a PHP object of its class.
pub struct EventListenerObject {
    class: String,
    interfaces: &'static [&'static str],
    listener: Arc<dyn EventListener>,
    methods: &'static [EventListenerMethod],
}

impl fmt::Debug for EventListenerObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EventListenerObject")
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

impl EventListenerObject {
    /// The listener of class `class` (which implements `interfaces`), as
    /// a value.
    pub fn value(
        class: impl Into<String>,
        interfaces: &'static [&'static str],
        listener: Arc<dyn EventListener>,
    ) -> Value {
        Self::with_methods(class, interfaces, listener, &[])
    }

    /// The listener, which PHP code can also call `methods` of.
    pub fn with_methods(
        class: impl Into<String>,
        interfaces: &'static [&'static str],
        listener: Arc<dyn EventListener>,
        methods: &'static [EventListenerMethod],
    ) -> Value {
        Value::new_object(Self {
            class: class.into(),
            interfaces,
            listener,
            methods,
        })
    }

    /// The listener a value of this kind holds.
    pub fn of(value: &Value) -> Option<Arc<dyn EventListener>> {
        let object = value.as_object()?.downcast_ref::<Self>()?;
        Some(Arc::clone(&object.listener))
    }
}

impl PhpObject for EventListenerObject {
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
            .map(|(_, f)| f(&*self.listener, arguments))
    }
}
