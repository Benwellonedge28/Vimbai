# Ownership

This file owns the migration reconciliation contract for Webhooks `migration/execution`. The planned target `src/migration/execution/migration_reconciliation.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1872.

Exact planned location: [pinned master](../../../WEBHOOKS-DESIGN.md) line 1872; design only, not implementation or execution evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Preserve redacted access-controlled evidence without retaining unnecessary private payloads. Reject invalid migration links; distinct unknown/failed/skipped fixture results never become pass. For migration reconciliation, resolve the original scoped identity and durable checkpoint. Preserve unresolved outcomes; never infer failure or success after a lost reply.

Reconciliation rule: Migration reconciliation reports precise lineage mismatches independent of row count equality.

# Integration

```text
sanitized operational data and bounded queue state
   ↓
migration reconciliation
   ↓
webhook operators and verification consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible migration reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `MigrationMismatch`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `retention_class`, `provider_status`, `fixture_edition`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two lists both length two exchange association of records X,Y; reconciliation reports the swapped mapping.

Apply [W05](../../../WEBHOOKS-ACCEPTANCE-169.md#w05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
