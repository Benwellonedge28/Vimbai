# Ownership

This file owns the proposed Sync Server api server documentary boundary. It identifies the owner-supplied observation as a logical record with fields `handoff_ref, API_contract_revision, observation_ref`, scoped to the originating owner and revision. The planned module is `rust/apps/sync-server/src/coordination/api_server.rs`; declared in `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1468`. No implementation or active configuration is supplied.

# Does not own

This file does not own authoritative records of API Server owner, financial commitment, independent policy, live operation, external exchange, or storage mutation. References are opaque and supplied by the relevant owner.

# Invariants

API request admission and Sync operation outcome are different records. A missing owner observation is explicitly unqualified rather than replaced by a default or inferred result.

# Integration

```text
API Server owner (synthetic reference observation)
    ↓
coordination/api_server.rs (documentary boundary)
    ↓
Sync Server coordination read-side report
```

The consumer receives a reference record carrying its origin and observed disposition, not authority to execute a change.

# Scalability

No semantic limit is imposed on the number of api server records. Report generation may use owner-defined pagination and configurable runtime budgets; a partial view carries its completeness status.

# Determinism

Identical field values and owner revisions yield an equivalent reference record. Comparison excludes arrival time, display name and host-local instance ordering.

# Resource safety

The documentary boundary retains only the supplied opaque references and explicitly bounded observation metadata. It does not acquire resources, connections, credentials, or background work.

# Errors

Missing evidence, incompatible revisions and conflicting observations remain distinguishable diagnostic outcomes. Neither an absent reference nor a failed report is a successful durable operation.

# Serialization

Use the Wire-owned versioned reference envelope; preserve absent versus explicitly reported unknown values and exact owner identifiers, without serializing private payloads or inventing a wire protocol.

# Testing

Proposed synthetic case (NotRun): API admitted request with absent Sync disposition remains unknown. Assert the owner reference and revision remain attributable, and no authoritative state changes.
