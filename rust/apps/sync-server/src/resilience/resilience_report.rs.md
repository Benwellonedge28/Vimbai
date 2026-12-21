# Ownership

This file owns the proposed Sync Server resilience report documentary boundary. It identifies the owner-supplied observation as a logical record with fields `report_ref, observation_refs, incomplete_dependency_refs`, scoped to the originating owner and revision. The planned module is `rust/apps/sync-server/src/resilience/resilience_report.rs`; declared in `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1514`. No implementation or active configuration is supplied.

# Does not own

This file does not own authoritative records of Runtime resilience reporting owner, financial commitment, independent policy, live operation, external exchange, or storage mutation. References are opaque and supplied by the relevant owner.

# Invariants

Partial dependency evidence remains visible after report aggregation. A missing owner observation is explicitly unqualified rather than replaced by a default or inferred result.

# Integration

```text
Runtime resilience reporting owner (synthetic reference observation)
    ↓
resilience/resilience_report.rs (documentary boundary)
    ↓
Sync Server resilience read-side report
```

The consumer receives a reference record carrying its origin and observed disposition, not authority to execute a change.

# Scalability

No semantic limit is imposed on the number of resilience report records. Report generation may use owner-defined pagination and configurable runtime budgets; a partial view carries its completeness status.

# Determinism

Identical field values and owner revisions yield an equivalent reference record. Comparison excludes arrival time, display name and host-local instance ordering.

# Resource safety

The documentary boundary retains only the supplied opaque references and explicitly bounded observation metadata. It does not acquire resources, connections, credentials, or background work.

# Errors

Missing evidence, incompatible revisions and conflicting observations remain distinguishable diagnostic outcomes. Neither an absent reference nor a failed report is a successful durable operation.

# Serialization

Use the Wire-owned versioned reference envelope; preserve absent versus explicitly reported unknown values and exact owner identifiers, without serializing private payloads or inventing a wire protocol.

# Testing

Proposed synthetic case (NotRun): Two dependencies expected, one reported; report not complete. Assert the owner reference and revision remain attributable, and no authoritative state changes.
