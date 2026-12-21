# Ownership

This file owns the proposed Sync Server uncertain acknowledgement documentary boundary. It identifies the owner-supplied observation as a logical record with fields `operation_ref, acknowledgement_observation_ref, authoritative_outcome_ref`, scoped to the originating owner and revision. The planned module is `rust/apps/sync-server/src/recovery/uncertain_acknowledgement.rs`; declared in `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1529`. No implementation or active configuration is supplied.

# Does not own

This file does not own authoritative records of Authoritative operation owner, financial commitment, independent policy, live operation, external exchange, or storage mutation. References are opaque and supplied by the relevant owner.

# Invariants

Uncertain acknowledgement cannot be resolved using a different operation identity. A missing owner observation is explicitly unqualified rather than replaced by a default or inferred result.

# Integration

```text
Authoritative operation owner (synthetic reference observation)
    ↓
recovery/uncertain_acknowledgement.rs (documentary boundary)
    ↓
Sync Server recovery read-side report
```

The consumer receives a reference record carrying its origin and observed disposition, not authority to execute a change.

# Scalability

No semantic limit is imposed on the number of uncertain acknowledgement records. Report generation may use owner-defined pagination and configurable runtime budgets; a partial view carries its completeness status.

# Determinism

Identical field values and owner revisions yield an equivalent reference record. Comparison excludes arrival time, display name and host-local instance ordering.

# Resource safety

The documentary boundary retains only the supplied opaque references and explicitly bounded observation metadata. It does not acquire resources, connections, credentials, or background work.

# Errors

Missing evidence, incompatible revisions and conflicting observations remain distinguishable diagnostic outcomes. Neither an absent reference nor a failed report is a successful durable operation.

# Serialization

Use the Wire-owned versioned reference envelope; preserve absent versus explicitly reported unknown values and exact owner identifiers, without serializing private payloads or inventing a wire protocol.

# Testing

Proposed synthetic case (NotRun): Ack absent for O1 but result present for O2 leaves O1 unknown. Assert the owner reference and revision remain attributable, and no authoritative state changes.
