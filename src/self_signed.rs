use std::collections::HashMap;
use std::sync::RwLock;

use uuid::Uuid;

use crate::{NodeDescriptor, NodeId, NodeIdProvider, NodeInfo, ProviderError};

/// A simple, local-only identity provider for development and testing.
///
/// Analogous to a self-signed certificate: trusted only by itself. Generates
/// UUID v4-based [`NodeId`] values and validates by checking its own issued set.
///
/// `SelfSignedProvider` is `Send + Sync` and safe to share across threads.
pub struct SelfSignedProvider {
    /// Maps descriptors to their issued NodeId.
    issued: RwLock<HashMap<NodeDescriptor, NodeId>>,
    /// Reverse map from NodeId bytes to NodeInfo for validation.
    reverse: RwLock<HashMap<Vec<u8>, NodeInfo>>,
}

impl SelfSignedProvider {
    pub fn new() -> Self {
        Self {
            issued: RwLock::new(HashMap::new()),
            reverse: RwLock::new(HashMap::new()),
        }
    }
}

impl Default for SelfSignedProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl NodeIdProvider for SelfSignedProvider {
    fn issue(&self, descriptor: &NodeDescriptor) -> Result<NodeId, ProviderError> {
        // Check if already issued (idempotent)
        {
            let issued = self.issued.read().unwrap();
            if let Some(id) = issued.get(descriptor) {
                return Ok(id.clone());
            }
        }

        // Issue new ID
        let id = NodeId(Uuid::new_v4().as_bytes().to_vec());
        let info = NodeInfo {
            capability: descriptor.capability.clone(),
            instance: descriptor.instance.clone(),
        };

        {
            let mut issued = self.issued.write().unwrap();
            // Double-check after acquiring write lock
            if let Some(existing) = issued.get(descriptor) {
                return Ok(existing.clone());
            }
            issued.insert(descriptor.clone(), id.clone());
        }
        {
            let mut reverse = self.reverse.write().unwrap();
            reverse.insert(id.0.clone(), info);
        }

        Ok(id)
    }

    fn validate(&self, id: &NodeId) -> Result<NodeInfo, ProviderError> {
        let reverse = self.reverse.read().unwrap();
        reverse.get(&id.0).cloned().ok_or(ProviderError::InvalidId)
    }
}
