# Ownership

This file owns the resilience module surface contract for Multimodal `resilience`. The planned target `src/resilience/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2337.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 2337 for `rust/crates/domains/multimodal/src/resilience/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Expose only the mapped local interfaces: `backoff.rs`, `checkpoints.rs`, `circuit_breaker.rs`, `corruption.rs`, `degradation.rs`, `fallback.rs`, `fault_isolation.rs`, `reconciliation.rs`, `recovery.rs`, `retry.rs`, `timeout.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the owner-local direct metadata contracts retry.rs, backoff.rs, circuit_breaker.rs, timeout.rs, fallback.rs, degradation.rs, checkpoints.rs, recovery.rs, reconciliation.rs, corruption.rs, fault_isolation.rs; façade presence is not evidence of runtime recognition, input completeness, owner commitment, access authority or effect execution.

Exact direct planned child contracts: `backoff.rs.md`, `checkpoints.rs.md`, `circuit_breaker.rs.md`, `corruption.rs.md`, `degradation.rs.md`, `fallback.rs.md`, `fault_isolation.rs.md`, `reconciliation.rs.md`, `recovery.rs.md`, `retry.rs.md`, `timeout.rs.md`.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
resilience module surface
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an isolated descriptor manifest for resilience against its 11 named direct child contracts; omitting fault_isolation.rs leaves it incomplete. Restoring that descriptor gives metadata closure only and no operational effect.

Case trace: [m06](../../MULTIMODAL-ACCEPTANCE-173.md#m06).

Apply [M06](../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
