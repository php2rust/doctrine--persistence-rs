//! A class and its parent that both declare a private property of the same
//! name: `ReflectionProperty` reads and writes the one its class declares,
//! on an object that keeps both. php2rust/doctrine--orm-rs records what PHP
//! does with them (`oracle/recorders/shadowed_properties.php`).
//!
//! Upstream: none

use std::borrow::Cow;
use std::sync::Mutex;

use php_value::{PhpArray, PhpObject, Thrown, Value};
use php2rust_doctrine_collections::reflection::RawProperties;
use php2rust_doctrine_persistence::php_reflection::{
    ClassInfo, PropertyInfo, ReflectionObject, ReflectionProperty, read_property, register_class,
    register_reflection_object,
};
use php2rust_doctrine_persistence::reflection::RuntimeReflectionProperty;

const BASE: &str = "Shadow\\Base";
const CHILD: &str = "Shadow\\Child";

/// A `Shadow\Child`: `$secret` of each class, and the parent's `$own`.
#[derive(Debug)]
struct Child(Mutex<[(&'static str, Option<Value>); 3]>);

impl Child {
    fn write(&self, name: &str, value: Option<Value>) -> Option<Result<(), Thrown>> {
        let mut properties = self.0.lock().unwrap();
        properties.iter_mut().find(|(known, _)| *known == name)?.1 = value;
        Some(Ok(()))
    }
}

impl PhpObject for Child {
    fn class(&self) -> &str {
        CHILD
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

impl RawProperties for Child {
    fn raw_property(&self, name: &str) -> Option<Result<Value, Thrown>> {
        let properties = self.0.lock().unwrap();
        let (_, value) = properties.iter().find(|(known, _)| *known == name)?;
        Some(
            value
                .clone()
                .ok_or_else(|| Thrown::new("Error", "uninitialized", 0)),
        )
    }
}

impl ReflectionObject for Child {
    fn set_raw_property(&self, name: &str, value: Value) -> Option<Result<(), Thrown>> {
        self.write(name, Some(value))
    }

    fn unset_raw_property(&self, name: &str) -> Option<Result<(), Thrown>> {
        self.write(name, None)
    }

    fn raw_property_key<'a>(&self, class: &str, name: &'a str) -> Cow<'a, str> {
        match (class, name) {
            (BASE, "secret") => Cow::Borrowed("base secret"),
            _ => Cow::Borrowed(name),
        }
    }
}

fn child() -> Child {
    let private = |name: &str| PropertyInfo::typed(name, "string", false).private();
    register_class(
        ClassInfo::class(BASE)
            .property(private("secret"))
            .property(private("own")),
    );
    register_class(
        ClassInfo::class(CHILD)
            .extends(BASE)
            .property(private("secret")),
    );
    register_reflection_object::<Child>();
    Child(Mutex::new([
        ("secret", Some("child".into())),
        ("base secret", Some("base".into())),
        ("own", Some("own".into())),
    ]))
}

#[test]
fn each_class_has_its_own_value() {
    let child = child();
    let of_base = ReflectionProperty::new(BASE, "secret").unwrap();
    let of_child = ReflectionProperty::new(CHILD, "secret").unwrap();
    assert_eq!(Value::from("base"), of_base.get_value(&child).unwrap());
    assert_eq!(Value::from("child"), of_child.get_value(&child).unwrap());

    of_base.set_value(&child, "changed".into()).unwrap();
    assert_eq!(Value::from("changed"), of_base.get_value(&child).unwrap());
    assert_eq!(Value::from("child"), of_child.get_value(&child).unwrap());

    of_child.unset_value(&child).unwrap();
    assert!(!of_child.is_initialized(&child));
    assert!(of_base.is_initialized(&child));
}

#[test]
fn another_private_property_goes_by_its_name() {
    let child = child();
    let own = ReflectionProperty::new(BASE, "own").unwrap();
    assert_eq!(Value::from("own"), own.get_value(&child).unwrap());
}

#[test]
fn runtime_reflection_reads_the_declaring_class() {
    let child = child();
    let of_base = RuntimeReflectionProperty::new(BASE, "secret").unwrap();
    assert_eq!(Value::from("base"), of_base.get_value(&child));
    of_base.set_value(&child, "changed".into()).unwrap();
    assert_eq!(Value::from("changed"), of_base.get_value(&child));
    // By name alone, it is the object's own choice.
    let by_name = read_property(&child, "secret").unwrap().unwrap();
    assert_eq!(Value::from("child"), by_name);
}
