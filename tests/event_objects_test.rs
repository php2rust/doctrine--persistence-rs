//! Event managers and event listeners as PHP objects.
//!
//! Upstream: none

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_event_manager::{
    EmptyEventArgs, EventArgs, EventListener, EventManager, ListenerError,
};
use php2rs_doctrine_persistence::event::{EventListenerObject, EventManagerObject};

#[derive(Default)]
struct Listener {
    enabled: AtomicBool,
    called: AtomicBool,
}

impl EventListener for Listener {
    fn call(&self, _event_name: &str, _event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        self.called.store(true, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn a_listener_keeps_its_methods() {
    let listener = Arc::new(Listener::default());
    let value = EventListenerObject::with_methods(
        "App\\Listener",
        &["Doctrine\\Common\\EventSubscriber"],
        Arc::clone(&listener) as Arc<dyn EventListener>,
        &[("enable", |listener, _| {
            if let Some(listener) = (listener as &dyn Any).downcast_ref::<Listener>() {
                listener.enabled.store(true, Ordering::SeqCst);
            }
            Ok(Value::Null)
        })],
    );
    let object = value.as_object().unwrap();
    assert!(object.instance_of("App\\Listener"));
    assert!(object.instance_of("Doctrine\\Common\\EventSubscriber"));
    assert_eq!(vec!["enable".to_owned()], object.methods());

    object.call_method("enable", &[]).unwrap().unwrap();
    assert!(listener.enabled.load(Ordering::SeqCst));

    EventListenerObject::of(&value)
        .unwrap()
        .call("onEvent", &EmptyEventArgs)
        .unwrap();
    assert!(listener.called.load(Ordering::SeqCst));
}

#[test]
fn an_event_manager_is_one_of_its_class_and_of_the_parent_class() {
    let manager = Arc::new(EventManager::new());
    let value = EventManagerObject::value("App\\EventManager", Arc::clone(&manager));
    let object = value.as_object().unwrap();
    assert!(object.instance_of("App\\EventManager"));
    assert!(object.instance_of("\\Doctrine\\Common\\EventManager"));
    assert!(!object.instance_of("App\\Other"));

    assert!(EventManagerObject::of(&value).is_some());
    let same = EventManagerObject::downcast::<EventManager>(&value).unwrap();
    assert!(Arc::ptr_eq(&manager, &same));
    assert!(EventManagerObject::downcast::<Listener>(&value).is_none());
}

#[test]
fn other_values_are_not_objects_of_these_kinds() {
    assert!(EventManagerObject::of(&Value::from("a")).is_none());
    assert!(EventListenerObject::of(&Value::Null).is_none());
}
