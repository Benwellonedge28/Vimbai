# Ownership

This file owns the proposed Sync Server interrupted connection documentary boundary. It identifies the owner-supplied observation as a logical record with fields `connection_ref, interruption_ref, operation_refs`, scoped to the originating owner and revision. The planned module is `rust/apps/sync-server/src/recovery/interrupted_connection.rs`; declared in `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1527`. No implementation or active configuration is supplied.

# Does not own

This file does not own authoritative records of Connection lifecycle owner, financial commitment, independent policy, live operation, external exchange, or storage mutation. References are opaque and supplied by the relevant owner.

# Invariants

A disconnected transport does not imply rollback of operations linked to it. A missing owner observation is explicitly unqualified rather than replaced by a default or inferred result.

# Integration

```text
Connection lifecycle owner (synthetic reference observation)
    ↓
recovery/interrupted_connection.rs (documentary boundary)
    ↓
Sync Server recovery read-side report
```

The consumer receives a reference record carrying its origin and observed disposition, not authority to execute a change.

# Scalability

No semantic limit is imposed on the number of interrupted connection records. Report generation may use owner-defined pagination and configurable runtime budgets; a partial view carries its completeness status.

# Determinism

Identical field values and owner revisions yield an equivalent reference record. Comparison excludes arrival time, display name and host-local instance ordering.

# Resource safety

The documentary boundary retains only the supplied opaque references and explicitly bounded observation metadata. It does not acquire resources, connections, credentials, or background work.

# Errors

Missing evidence, incompatible revisions and conflicting observations remain distinguishable diagnostic outcomes. Neither an absent reference nor a failed report is a successful durable operation.

# Serialization

Use the Wire-owned versioned reference envelope; preserve absent versus explicitly reported unknown values and exact owner identifiers, without serializing private payloads or inventing a wire protocol.

# Testing

Proposed synthetic case (NotRun): Connection lost with operation O1 owner committed retains commit evidence. Assert the owner reference and revision remain attributable, and no authoritative state changes.
