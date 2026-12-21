# Ownership

This file owns the proposed Sync Server dependency recovery documentary boundary. It identifies the owner-supplied observation as a logical record with fields `dependency_ref, recovery_observation_ref, operation_outcome_refs`, scoped to the originating owner and revision. The planned module is `rust/apps/sync-server/src/recovery/dependency_recovery.rs`; declared in `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1531`. No implementation or active configuration is supplied.

# Does not own

This file does not own authoritative records of Dependency health and recovery owners, financial commitment, independent policy, live operation, external exchange, or storage mutation. References are opaque and supplied by the relevant owner.

# Invariants

A recovered dependency cannot imply recovered operations. A missing owner observation is explicitly unqualified rather than replaced by a default or inferred result.

# Integration

```text
Dependency health and recovery owners (synthetic reference observation)
    ↓
recovery/dependency_recovery.rs (documentary boundary)
    ↓
Sync Server recovery read-side report
```

The consumer receives a reference record carrying its origin and observed disposition, not authority to execute a change.

# Scalability

No semantic limit is imposed on the number of dependency recovery records. Report generation may use owner-defined pagination and configurable runtime budgets; a partial view carries its completeness status.

# Determinism

Identical field values and owner revisions yield an equivalent reference record. Comparison excludes arrival time, display name and host-local instance ordering.

# Resource safety

The documentary boundary retains only the supplied opaque references and explicitly bounded observation metadata. It does not acquire resources, connections, credentials, or background work.

# Errors

Missing evidence, incompatible revisions and conflicting observations remain distinguishable diagnostic outcomes. Neither an absent reference nor a failed report is a successful durable operation.

# Serialization

Use the Wire-owned versioned reference envelope; preserve absent versus explicitly reported unknown values and exact owner identifiers, without serializing private payloads or inventing a wire protocol.

# Testing

Proposed synthetic case (NotRun): Database healthy after interruption while O1 unknown remains unknown. Assert the owner reference and revision remain attributable, and no authoritative state changes.
