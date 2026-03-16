use node_identity::{NodeDescriptor, NodeIdProvider, ProviderError, SelfSignedProvider};

/// Demonstrates the multi-provider scenario: IDs issued by one provider
/// are rejected by another, simulating the trust boundary between
/// a self-signed (dev) provider and a foreign provider.
#[test]
fn multi_provider_trust_boundary() {
    let dev_provider = SelfSignedProvider::new();
    let foreign_provider = SelfSignedProvider::new();

    // Dev provider issues identities for two capabilities
    let accounting_id = dev_provider
        .issue(&NodeDescriptor::new("accounting", "1"))
        .unwrap();
    let crm_id = dev_provider
        .issue(&NodeDescriptor::new("crm", "1"))
        .unwrap();

    // Dev provider can validate its own IDs
    let accounting_info = dev_provider.validate(&accounting_id).unwrap();
    assert_eq!(accounting_info.capability, "accounting");
    assert_eq!(accounting_info.instance, "1");

    let crm_info = dev_provider.validate(&crm_id).unwrap();
    assert_eq!(crm_info.capability, "crm");
    assert_eq!(crm_info.instance, "1");

    // Foreign provider rejects IDs it didn't issue
    assert!(matches!(
        foreign_provider.validate(&accounting_id),
        Err(ProviderError::InvalidId)
    ));
    assert!(matches!(
        foreign_provider.validate(&crm_id),
        Err(ProviderError::InvalidId)
    ));

    // Foreign provider's own IDs are independent
    let foreign_accounting = foreign_provider
        .issue(&NodeDescriptor::new("accounting", "1"))
        .unwrap();

    // Same descriptor, different provider -> different ID
    assert_ne!(accounting_id, foreign_accounting);

    // Each provider validates only its own
    assert!(dev_provider.validate(&foreign_accounting).is_err());
    assert!(foreign_provider.validate(&foreign_accounting).is_ok());
}
