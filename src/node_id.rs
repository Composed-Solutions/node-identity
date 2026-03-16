use serde::{Deserialize, Serialize};
use std::fmt;
use std::hash::{Hash, Hasher};

/// An opaque, strongly-typed node identifier.
///
/// `NodeId` wraps an internal byte representation and cannot be constructed
/// directly by external consumers. It must be obtained through a
/// [`NodeIdProvider`](crate::NodeIdProvider).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NodeId(pub(crate) Vec<u8>);

impl Hash for NodeId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in &self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// Describes a node for identity issuance.
///
/// Contains the capability name and instance identifier needed to issue a
/// [`NodeId`].
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeDescriptor {
    /// The capability name (e.g., "accounting", "crm").
    pub capability: String,
    /// The instance identifier (e.g., "1", "us-east-2a").
    pub instance: String,
}

impl NodeDescriptor {
    pub fn new(capability: impl Into<String>, instance: impl Into<String>) -> Self {
        Self {
            capability: capability.into(),
            instance: instance.into(),
        }
    }
}

/// Metadata about a validated [`NodeId`].
///
/// Returned by [`NodeIdProvider::validate`](crate::NodeIdProvider::validate)
/// on success.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeInfo {
    /// The capability name associated with this node.
    pub capability: String,
    /// The instance identifier associated with this node.
    pub instance: String,
}
