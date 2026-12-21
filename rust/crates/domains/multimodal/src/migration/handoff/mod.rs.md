# Ownership

This file owns the migration / handoff module surface contract for Multimodal `migration/handoff`. The planned target `src/migration/handoff/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1675.

Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1675; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Expose only the mapped local interfaces: `evidence.rs`, `observations.rs`, `progress.rs`, `uncertainties.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: A document migration handoff facade preserves evidence, observation, progress and uncertainty records separately. Direct child contracts: `evidence.rs`, `observations.rs`, `progress.rs`, `uncertainties.rs`.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
migration / handoff module surface
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible migration / handoff module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional archive migration showing two pages observed and third missing; present both observed references and uncertainty, not complete handoff.

Apply [M06](../../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
