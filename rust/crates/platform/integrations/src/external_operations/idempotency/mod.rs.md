# Ownership

This file owns the external operations / idempotency module surface contract for Integrations `external_operations/idempotency`. The planned target `src/external_operations/idempotency/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1364.

Exact planned location: [pinned master](../../../INTEGRATIONS-DESIGN.md) line 1364; design only, not implementation or execution evidence.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Separate durable local staging, external transport, provider processing and owner effect. Only separately confirmed Banking, ledger or domain results may upgrade the business state. Expose the mapped local interfaces: `conflicting_request.rs`, `duplicate_request.rs`, `idempotency_key.rs`, `request_fingerprint.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Historical request identity records distinguish duplicates, conflicting observations and separately documented owner results. Exact direct child contracts: `conflicting_request.rs`, `duplicate_request.rs`, `idempotency_key.rs`, `request_fingerprint.rs`.

# Integration

```text
qualified application request and provider/owner evidence
   ↓
external operations / idempotency module surface
   ↓
scoped reconciliation and authorized read consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible external operations / idempotency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `ConflictingReference`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_evidence_ref`, `external_reference`, `owner_effect_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two recorded observations share original operation ID but differ in opaque request reference; surface distinct observations without creating a new operation.

Apply [I03](../../../INTEGRATIONS-ACCEPTANCE-169.md#i03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
