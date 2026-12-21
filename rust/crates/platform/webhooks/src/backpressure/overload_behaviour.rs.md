# Ownership

This file owns the overload behaviour contract for Webhooks `backpressure`. The planned target `src/backpressure/overload_behaviour.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1420.

Exact planned location: [pinned master](../../WEBHOOKS-DESIGN.md) line 1420; design only, not implementation or execution evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Preserve redacted access-controlled evidence without retaining unnecessary private payloads. Reject invalid migration links; distinct unknown/failed/skipped fixture results never become pass. For overload behaviour, record the backpressure fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: An overload observation preserves work already recorded and unknown or incomplete outcomes as separate states.

# Integration

```text
sanitized operational data and bounded queue state
   ↓
overload behaviour
   ↓
webhook operators and verification consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible overload behaviour work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `MigrationMismatch`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `retention_class`, `provider_status`, `fixture_edition`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic overload record shows one confirmed observation and one unknown; both remain independently visible, no complete total.

Apply [W05](../../WEBHOOKS-ACCEPTANCE-169.md#w05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
