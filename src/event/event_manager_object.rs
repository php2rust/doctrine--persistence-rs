//! [`EventManagerObject`]: an event manager as a PHP object of its class.
//!
//! PHP passes the event manager itself. Here a container that holds
//! [`Value`]s passes this object. `DoctrineBundle` and
//! `DoctrineMongoDBBundle` both use it, because an application with both
//! has one `ContainerAwareEventManager` class for the ORM's connections
//! and the ODM's.
//!
//! Upstream: none

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_doctrine_event_manager::EventManagerInterface;

/// `Doctrine\Common\EventManager::class`.
const EVENT_MANAGER: &str = "Doctrine\\Common\\EventManager";

/// An event manager, as a PHP object of its class.
pub struct EventManagerObject {
    class: String,
    manager: Arc<dyn EventManagerInterface>,
    /// The same manager, for [`EventManagerObject::downcast()`].
    any: Arc<dyn Any + Send + Sync>,
}

impl fmt::Debug for EventManagerObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EventManagerObject")
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

impl EventManagerObject {
    /// The event manager of class `class` (`EventManager` or a class that
    /// extends it), as a value.
    pub fn value<T: EventManagerInterface + 'static>(
        class: impl Into<String>,
        manager: Arc<T>,
    ) -> Value {
        Value::new_object(Self {
            class: class.into(),
            manager: Arc::clone(&manager) as Arc<dyn EventManagerInterface>,
            any: manager,
        })
    }

    /// The event manager a value of this kind holds.
    pub fn of(value: &Value) -> Option<Arc<dyn EventManagerInterface>> {
        let object = value.as_object()?.downcast_ref::<Self>()?;
        Some(Arc::clone(&object.manager))
    }

    /// The event manager a value of this kind holds, when it is a `T`.
    pub fn downcast<T: Any + Send + Sync>(value: &Value) -> Option<Arc<T>> {
        let object = value.as_object()?.downcast_ref::<Self>()?;
        Arc::clone(&object.any).downcast().ok()
    }
}

impl PhpObject for EventManagerObject {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        self.class.eq_ignore_ascii_case(class) || EVENT_MANAGER.eq_ignore_ascii_case(class)
    }
}
