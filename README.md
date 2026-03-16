# node-identity

Shared node identity primitive for the Composed Solutions platform.

Provides a strongly-typed `NodeId` for identifying capability instances across distributed libraries (causal-clock, observability, etc.), and a `NodeIdProvider` trait for issuing and validating identities.

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
node-identity = "0.1"
```

### Issuing and validating identities

```rust
use node_identity::{NodeDescriptor, NodeIdProvider, SelfSignedProvider};

let provider = SelfSignedProvider::new();

// Issue an identity for a capability instance
let id = provider
    .issue(&NodeDescriptor::new("accounting", "1"))
    .unwrap();

// Validate it later
let info = provider.validate(&id).unwrap();
assert_eq!(info.capability, "accounting");
assert_eq!(info.instance, "1");
```

### Idempotent issuance

Calling `issue` with the same descriptor returns the same `NodeId`:

```rust
let id1 = provider.issue(&NodeDescriptor::new("crm", "1")).unwrap();
let id2 = provider.issue(&NodeDescriptor::new("crm", "1")).unwrap();
assert_eq!(id1, id2);
```

### Trust boundaries

Each provider only validates IDs it issued — like a self-signed certificate:

```rust
let provider_a = SelfSignedProvider::new();
let provider_b = SelfSignedProvider::new();

let id = provider_a.issue(&NodeDescriptor::new("accounting", "1")).unwrap();

assert!(provider_a.validate(&id).is_ok());
assert!(provider_b.validate(&id).is_err()); // foreign ID rejected
```

### Using as a trait object

`NodeIdProvider` is object-safe:

```rust
let provider = SelfSignedProvider::new();
let dyn_provider: &dyn NodeIdProvider = &provider;
let id = dyn_provider.issue(&NodeDescriptor::new("test", "1")).unwrap();
```

## Implementing a custom provider

`SelfSignedProvider` is for development and testing. Production deployments implement `NodeIdProvider` against a trusted authority:

```rust
use node_identity::{NodeDescriptor, NodeId, NodeIdProvider, NodeInfo, ProviderError};

struct MyTrustedProvider { /* ... */ }

impl NodeIdProvider for MyTrustedProvider {
    fn issue(&self, descriptor: &NodeDescriptor) -> Result<NodeId, ProviderError> {
        // Call your identity service...
        todo!()
    }

    fn validate(&self, id: &NodeId) -> Result<NodeInfo, ProviderError> {
        // Verify against your authority...
        todo!()
    }
}
```

## Serialization

All types implement serde `Serialize`/`Deserialize`. No wire format is prescribed — choose whatever fits your transport (JSON, MessagePack, bincode, etc.).

## License

MIT
