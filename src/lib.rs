//! An unofficial Rust port of
//! [doctrine/persistence](https://github.com/doctrine/persistence) 4.2.1: the
//! interfaces and base classes that the Doctrine object mappers share.
//!
//! A PHP interface is a trait over shared objects (`Arc<dyn Trait>`, with `&self`
//! methods). An abstract class is a trait whose provided methods are the concrete
//! ones, over a state struct. Objects are [`Object`]s and a PHP exception is a
//! [`Thrown`]. The classes that the reflection of PHP finds are declared in
//! [`php_reflection`].
//!
//! [`Object`]: php2rs_compatibility_tools::value::Object
//! [`Thrown`]: php2rs_compatibility_tools::value::Thrown
//!
//! ```
//! use php2rs_doctrine_persistence::mapping::driver::{MappingDriver, MappingDriverChain};
//! use php2rs_doctrine_persistence::mapping::RuntimeReflectionService;
//! use php2rs_doctrine_persistence::mapping::ReflectionService;
//! use php2rs_doctrine_persistence::php_reflection::{ClassInfo, register_class};
//!
//! register_class(ClassInfo::class("App\\Entity\\Base"));
//! register_class(ClassInfo::class("App\\Entity\\User").extends("App\\Entity\\Base"));
//!
//! let reflection = RuntimeReflectionService::new();
//! assert_eq!(
//!     reflection.get_parent_classes("App\\Entity\\User").unwrap(),
//!     ["App\\Entity\\Base"]
//! );
//! assert_eq!(reflection.get_class_short_name("App\\Entity\\User").unwrap(), "User");
//!
//! let chain = MappingDriverChain::new();
//! assert!(chain.is_transient("App\\Entity\\User").unwrap());
//! let error = reflection.get_parent_classes("App\\Missing").unwrap_err();
//! assert_eq!(error.message, "Class 'App\\Missing' does not exist");
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/doctrine--persistence-rs/blob/main/docs/differences.md
//!
//! Upstream: none

#![forbid(unsafe_code)]

#[cfg(doctest)]
#[doc = include_str!("../docs/port.md")]
struct ReadmeExample;

mod abstract_manager_registry;
pub mod cache;
mod connection_registry;
pub mod deprecations;
pub mod event;
mod manager_registry;
pub mod mapping;
mod notify_property_changed;
mod object_manager;
mod object_manager_decorator;
mod object_repository;
pub mod php_reflection;
mod poison;
mod property_changed_listener;
pub mod proxy;
pub mod reflection;

pub use abstract_manager_registry::{AbstractManagerRegistry, ManagerRegistryState, Service};
pub use connection_registry::{Connection, ConnectionRegistry};
pub use manager_registry::{ManagerRegistry, Managers};
pub use notify_property_changed::NotifyPropertyChanged;
pub use object_manager::ObjectManager;
pub use object_manager_decorator::ObjectManagerDecorator;
pub use object_repository::ObjectRepository;
pub use property_changed_listener::PropertyChangedListener;
pub use proxy::Proxy;
