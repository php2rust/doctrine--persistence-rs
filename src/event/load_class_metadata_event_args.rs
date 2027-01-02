//! Class that holds event arguments for a loadMetadata event.
//!
//! Upstream: doctrine/persistence src/Event/LoadClassMetadataEventArgs.php

use std::sync::Arc;

use php2rs_doctrine_event_manager::EventArgs;

use crate::ObjectManager;
use crate::mapping::ClassMetadata;

/// `Doctrine\Persistence\Event\LoadClassMetadataEventArgs`: the metadata that
/// was loaded, and the object manager.
pub struct LoadClassMetadataEventArgs {
    class_metadata: Arc<dyn ClassMetadata>,
    object_manager: Arc<dyn ObjectManager>,
}

impl LoadClassMetadataEventArgs {
    /// `new LoadClassMetadataEventArgs($classMetadata, $objectManager)`.
    pub fn new(
        class_metadata: Arc<dyn ClassMetadata>,
        object_manager: Arc<dyn ObjectManager>,
    ) -> Self {
        Self {
            class_metadata,
            object_manager,
        }
    }

    /// Retrieves the associated `ClassMetadata`.
    pub fn get_class_metadata(&self) -> &Arc<dyn ClassMetadata> {
        &self.class_metadata
    }

    /// Retrieves the associated `ObjectManager`.
    pub fn get_object_manager(&self) -> &Arc<dyn ObjectManager> {
        &self.object_manager
    }
}

impl EventArgs for LoadClassMetadataEventArgs {}
