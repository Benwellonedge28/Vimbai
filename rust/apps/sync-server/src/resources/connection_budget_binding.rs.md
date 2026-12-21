# Ownership

This file owns the proposed Sync Server connection budget binding documentary boundary. It identifies the owner-supplied observation as a logical record with fields `workload_ref, connection_budget_ref, observation_ref`, scoped to the originating owner and revision. The planned module is `rust/apps/sync-server/src/resources/connection_budget_binding.rs`; declared in `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1490`. No implementation or active configuration is supplied.

# Does not own

This file does not own authoritative records of Shared runtime budget owner, financial commitment, independent policy, live operation, external exchange, or storage mutation. References are opaque and supplied by the relevant owner.

# Invariants

Connection count observations describe resources, not the number of supported Books. A missing owner observation is explicitly unqualified rather than replaced by a default or inferred result.

# Integration

```text
Shared runtime budget owner (synthetic reference observation)
    ↓
resources/connection_budget_binding.rs (documentary boundary)
    ↓
Sync Server resources read-side report
```

The consumer receives a reference record carrying its origin and observed disposition, not authority to execute a change.

# Scalability

No semantic limit is imposed on the number of connection budget binding records. Report generation may use owner-defined pagination and configurable runtime budgets; a partial view carries its completeness status.

# Determinism

Identical field values and owner revisions yield an equivalent reference record. Comparison excludes arrival time, display name and host-local instance ordering.

# Resource safety

The documentary boundary retains only the supplied opaque references and explicitly bounded observation metadata. It does not acquire resources, connections, credentials, or background work.

# Errors

Missing evidence, incompatible revisions and conflicting observations remain distinguishable diagnostic outcomes. Neither an absent reference nor a failed report is a successful durable operation.

# Serialization

Use the Wire-owned versioned reference envelope; preserve absent versus explicitly reported unknown values and exact owner identifiers, without serializing private payloads or inventing a wire protocol.

# Testing

Proposed synthetic case (NotRun): Equal connections for two workloads with distinct Book populations does not imply equal Books. Assert the owner reference and revision remain attributable, and no authoritative state changes.
