//! `ObjectManager::into_any()`: `$manager instanceof SubInterface`. No
//! upstream test; a manager that keeps the default is no sub-interface.
//!
//! Upstream: none (doctrine/persistence src/ObjectManager.php)

use std::sync::Arc;

use php2rust_doctrine_persistence::ObjectManager;

use crate::common::MockObjectManager;

#[test]
fn the_default_is_no_sub_interface() {
    let manager: Arc<dyn ObjectManager> = MockObjectManager::new();
    assert!(manager.into_any().is_none());
}
