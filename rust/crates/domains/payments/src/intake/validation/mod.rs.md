# Ownership

This file owns the intake / validation module surface contract for Payments `intake/validation`. The planned target `src/intake/validation/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 1070.

Exact owning design pin: [rust/crates/domains/payments/PAYMENTS-DESIGN.md:1070](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L1070).

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Expose declared child interfaces: `authenticity_binding.rs`, `replay_validation.rs`, `schema_validation.rs`, `signature_evidence_binding.rs`, `source_validation.rs`, `timestamp_validation.rs`. Import is inert and cannot approve or move money.

**File-specific invariant:** Intake validation record catalogue preserves original source edition and supplied review/result metadata, not a verification service or outcome decision. Exact local direct children: source_validation.rs, authenticity_binding.rs, signature_evidence_binding.rs, schema_validation.rs, replay_validation.rs, timestamp_validation.rs. Direct owner-local child contracts: `authenticity_binding.rs.md`, `replay_validation.rs.md`, `schema_validation.rs.md`, `signature_evidence_binding.rs.md`, `source_validation.rs.md`, `timestamp_validation.rs.md`.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
intake / validation module surface
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible intake / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IntakeIncomplete`, `UnknownCurrency`, `SourceConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `SourceRowId`, `ScopedProviderRef`, `ExactAmount`, `Currency`, `RateRef`, `ObservedAt`, `SourceEvidence`, `ReviewStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M](../../../PAYMENTS-ACCEPTANCE-158.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic imports share a label and distinct source IDs; one lacks supplied review evidence pointer. Reader shows independent metadata statuses without processing real credentials or payments.

Original acceptance trace: `rust/crates/domains/payments/PAYMENTS-ACCEPTANCE-158.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
