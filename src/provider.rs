use crate::{NodeDescriptor, NodeId, NodeInfo, ProviderError};

/// Trait for issuing and validating node identities.
///
/// Implementations range from simple (e.g., [`SelfSignedProvider`](crate::SelfSignedProvider)
/// for development) to production-grade (backed by a trusted third-party authority).
///
/// This trait is object-safe, so it can be used as `dyn NodeIdProvider`.
pub trait NodeIdProvider {
    /// Issue a [`NodeId`] for the described node.
    ///
    /// Issuance is idempotent: calling `issue` with the same descriptor on the
    /// same provider instance returns the same `NodeId`.
    fn issue(&self, descriptor: &NodeDescriptor) -> Result<NodeId, ProviderError>;

    /// Validate a [`NodeId`] and return metadata about it.
    ///
    /// Returns [`ProviderError::InvalidId`] if the ID was not issued by this provider.
    fn validate(&self, id: &NodeId) -> Result<NodeInfo, ProviderError>;
}
