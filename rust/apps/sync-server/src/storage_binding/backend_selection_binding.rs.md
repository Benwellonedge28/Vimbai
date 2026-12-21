# Ownership

This file owns the proposed Sync Server backend selection binding documentary boundary. It identifies the owner-supplied observation as a logical record with fields `requested_profile_ref, selected_backend_ref, selection_evidence_ref`, scoped to the originating owner and revision. The planned module is `rust/apps/sync-server/src/storage_binding/backend_selection_binding.rs`; declared in `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1385`. No implementation or active configuration is supplied.

# Does not own

This file does not own authoritative records of Database backend selector owner, financial commitment, independent policy, live operation, external exchange, or storage mutation. References are opaque and supplied by the relevant owner.

# Invariants

A configured profile is not proof that its backend was selected. A missing owner observation is explicitly unqualified rather than replaced by a default or inferred result.

# Integration

```text
Database backend selector owner (synthetic reference observation)
    ↓
storage_binding/backend_selection_binding.rs (documentary boundary)
    ↓
Sync Server storage binding read-side report
```

The consumer receives a reference record carrying its origin and observed disposition, not authority to execute a change.

# Scalability

No semantic limit is imposed on the number of backend selection binding records. Report generation may use owner-defined pagination and configurable runtime budgets; a partial view carries its completeness status.

# Determinism

Identical field values and owner revisions yield an equivalent reference record. Comparison excludes arrival time, display name and host-local instance ordering.

# Resource safety

The documentary boundary retains only the supplied opaque references and explicitly bounded observation metadata. It does not acquire resources, connections, credentials, or background work.

# Errors

Missing evidence, incompatible revisions and conflicting observations remain distinguishable diagnostic outcomes. Neither an absent reference nor a failed report is a successful durable operation.

# Serialization

Use the Wire-owned versioned reference envelope; preserve absent versus explicitly reported unknown values and exact owner identifiers, without serializing private payloads or inventing a wire protocol.

# Testing

Proposed synthetic case (NotRun): Requested P2 with evidence selecting P1 remains contradictory, not selected P2. Assert the owner reference and revision remain attributable, and no authoritative state changes.
