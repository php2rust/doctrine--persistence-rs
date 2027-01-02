//! The `StaticPHPDriver` calls a static `loadMetadata()` method on your entity
//! classes where you can manually populate the `ClassMetadata` instance.
//!
//! The static method is the class's `ClassInfo::load_metadata`
//! (`php_reflection`).
//!
//! Upstream: doctrine/persistence src/Mapping/Driver/StaticPHPDriver.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::mapping::ClassMetadata;
use crate::mapping::driver::{ClassLocator, ColocatedMappingDriver, MappingDriver};
use crate::php_reflection;

/// `Doctrine\Persistence\Mapping\Driver\StaticPHPDriver`: calls the static
/// method `loadMetadata()` of the class.
pub struct StaticPHPDriver {
    colocated: ColocatedMappingDriver,
}

/// The constructor's argument: paths or a class locator.
pub enum StaticPHPDriverPaths {
    /// Paths to look for classes in.
    Paths(Vec<String>),
    /// A `ClassLocator`.
    Locator(Arc<dyn ClassLocator>),
}

impl StaticPHPDriver {
    /// The PHP class name.
    pub const CLASS: &str = "Doctrine\\Persistence\\Mapping\\Driver\\StaticPHPDriver";

    /// `new StaticPHPDriver($paths)`.
    pub fn new(paths: StaticPHPDriverPaths) -> Self {
        let colocated = ColocatedMappingDriver::new(Self::CLASS);
        match paths {
            StaticPHPDriverPaths::Locator(locator) => colocated.set_class_locator(locator),
            StaticPHPDriverPaths::Paths(paths) => colocated.add_paths(&paths),
        }
        Self { colocated }
    }
}

impl MappingDriver for StaticPHPDriver {
    fn load_metadata_for_class(
        &self,
        class_name: &str,
        metadata: &dyn ClassMetadata,
    ) -> Result<(), Thrown> {
        if let Some(result) = php_reflection::call_load_metadata(class_name, metadata) {
            return result;
        }
        let message = match php_reflection::class_info(class_name) {
            None => format!("Class \"{class_name}\" not found"),
            Some(class)
                if php_reflection::find_method(class.name(), "loadMetadata")
                    .is_some_and(|method| !method.is_static()) =>
            {
                format!(
                    "Non-static method {}::loadMetadata() cannot be called statically",
                    class.name()
                )
            }
            Some(class) => format!("Call to undefined method {}::loadMetadata()", class.name()),
        };
        Err(Thrown::new("Error", message, 0))
    }

    fn get_all_class_names(&self) -> Result<Vec<String>, Thrown> {
        self.colocated
            .get_all_class_names(|class_name| self.is_transient(class_name))
    }

    fn is_transient(&self, class_name: &str) -> Result<bool, Thrown> {
        Ok(!php_reflection::method_exists(class_name, "loadMetadata"))
    }
}
