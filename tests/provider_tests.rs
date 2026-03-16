use node_identity::{NodeDescriptor, NodeIdProvider, ProviderError, SelfSignedProvider};

#[test]
fn issue_and_validate_round_trip() {
    let provider = SelfSignedProvider::new();
    let desc = NodeDescriptor::new("crm", "2");
    let id = provider.issue(&desc).unwrap();
    let info = provider.validate(&id).unwrap();
    assert_eq!(info.capability, "crm");
    assert_eq!(info.instance, "2");
}

#[test]
fn reject_foreign_id() {
    let provider_a = SelfSignedProvider::new();
    let provider_b = SelfSignedProvider::new();

    let id = provider_a
        .issue(&NodeDescriptor::new("accounting", "1"))
        .unwrap();

    let result = provider_b.validate(&id);
    assert!(matches!(result, Err(ProviderError::InvalidId)));
}

#[test]
fn idempotent_issuance() {
    let provider = SelfSignedProvider::new();
    let desc = NodeDescriptor::new("accounting", "1");
    let id1 = provider.issue(&desc).unwrap();
    let id2 = provider.issue(&desc).unwrap();
    assert_eq!(id1, id2);
}

#[test]
fn concurrent_issuance() {
    use std::sync::Arc;
    use std::thread;

    let provider = Arc::new(SelfSignedProvider::new());
    let mut handles = vec![];

    for i in 0..10 {
        let provider = Arc::clone(&provider);
        handles.push(thread::spawn(move || {
            let desc = NodeDescriptor::new("worker", &i.to_string());
            provider.issue(&desc).unwrap()
        }));
    }

    let ids: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();

    // All IDs for distinct descriptors must be distinct
    let unique: std::collections::HashSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), 10);
}

#[test]
fn object_safety() {
    let provider = SelfSignedProvider::new();
    let dyn_provider: &dyn NodeIdProvider = &provider;
    let id = dyn_provider
        .issue(&NodeDescriptor::new("test", "1"))
        .unwrap();
    let info = dyn_provider.validate(&id).unwrap();
    assert_eq!(info.capability, "test");
}

#[test]
fn send_sync_bounds() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<SelfSignedProvider>();
}

#[test]
fn provider_error_display() {
    let err = ProviderError::InvalidId;
    let msg = format!("{err}");
    assert!(!msg.is_empty());
    assert!(msg.contains("not recognized"));
}
