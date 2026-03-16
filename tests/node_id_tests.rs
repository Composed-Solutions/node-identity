use std::collections::HashSet;

use node_identity::{NodeDescriptor, NodeIdProvider, SelfSignedProvider};

#[test]
fn node_id_equality_same_descriptor() {
    let provider = SelfSignedProvider::new();
    let desc = NodeDescriptor::new("accounting", "1");
    let id1 = provider.issue(&desc).unwrap();
    let id2 = provider.issue(&desc).unwrap();
    assert_eq!(id1, id2, "same descriptor must produce equal IDs");
}

#[test]
fn node_id_inequality_different_descriptors() {
    let provider = SelfSignedProvider::new();
    let id1 = provider
        .issue(&NodeDescriptor::new("accounting", "1"))
        .unwrap();
    let id2 = provider
        .issue(&NodeDescriptor::new("crm", "1"))
        .unwrap();
    assert_ne!(id1, id2, "different descriptors must produce different IDs");
}

#[test]
fn node_id_hashing() {
    let provider = SelfSignedProvider::new();
    let desc = NodeDescriptor::new("accounting", "1");
    let id1 = provider.issue(&desc).unwrap();
    let id2 = provider.issue(&desc).unwrap();

    let mut set = HashSet::new();
    set.insert(id1.clone());
    assert!(set.contains(&id2), "equal IDs must hash the same");
}

#[test]
fn node_id_display_is_nonempty() {
    let provider = SelfSignedProvider::new();
    let id = provider
        .issue(&NodeDescriptor::new("test", "1"))
        .unwrap();
    let display = format!("{id}");
    assert!(!display.is_empty(), "Display output must be non-empty");
    assert!(
        display.chars().all(|c| c.is_ascii_hexdigit()),
        "Display output must be hex: {display}"
    );
}

#[test]
fn node_id_clone_is_equal() {
    let provider = SelfSignedProvider::new();
    let id = provider
        .issue(&NodeDescriptor::new("test", "1"))
        .unwrap();
    let cloned = id.clone();
    assert_eq!(id, cloned);
}

#[test]
fn node_id_serde_round_trip() {
    let provider = SelfSignedProvider::new();
    let id = provider
        .issue(&NodeDescriptor::new("accounting", "1"))
        .unwrap();
    let json = serde_json::to_string(&id).unwrap();
    let deserialized: node_identity::NodeId = serde_json::from_str(&json).unwrap();
    assert_eq!(id, deserialized);
}

#[test]
fn node_id_deserialize_invalid_data() {
    let result = serde_json::from_str::<node_identity::NodeId>("\"not valid base\"???");
    assert!(result.is_err());
}

#[test]
fn node_descriptor_fields() {
    let desc = NodeDescriptor::new("accounting", "1");
    assert_eq!(desc.capability, "accounting");
    assert_eq!(desc.instance, "1");
}
