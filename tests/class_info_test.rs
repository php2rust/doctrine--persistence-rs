//! `ClassInfo::interfaces()`: what the declaration of a class names.
//!
//! Upstream: none

use php2rs_doctrine_persistence::php_reflection::{ClassInfo, MethodInfo, Visibility};

#[test]
fn a_declaration_gives_its_own_interfaces_in_order() {
    let info = ClassInfo::class("App\\Tag")
        .implements("Stringable")
        .implements("JsonSerializable");
    assert_eq!(["Stringable", "JsonSerializable"], info.interfaces());
}

#[test]
fn a_private_method_is_not_public() {
    let method = MethodInfo::new("reset").visibility(Visibility::Private);
    assert!(method.is_private());
}
