# Ownership

This file owns the endpoint lookup contract for Webhooks `benches`. The planned target `benches/endpoint_lookup.rs` appears in the [pinned master](../WEBHOOKS-DESIGN.md) at source line 2521.

Exact repository placement verified against pinned master line 2521; planned design only, not implementation evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Preserve redacted access-controlled evidence without retaining unnecessary private payloads. Reject invalid migration links; distinct unknown/failed/skipped fixture results never become pass. Use isolated synthetic endpoint lookup fixtures. Assert scoped results and no unintended deliveries or writes. Lack of a provider fixture is NotRun.

Reconciliation rule: An isolated benchmark describes lookup of synthetic endpoint catalogue IDs by edition; the recorded timing is not evidence of a live endpoint or release.

# Integration

```text
sanitized operational data and bounded queue state
   ↓
endpoint lookup
   ↓
webhook operators and verification consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible endpoint lookup work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `MigrationMismatch`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `retention_class`, `provider_status`, `fixture_edition`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic catalogue contains two endpoint IDs with identical display labels; look up each by exact identity, retaining both results and reporting no delivery.

Apply [W05](../WEBHOOKS-ACCEPTANCE-169.md#w05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
