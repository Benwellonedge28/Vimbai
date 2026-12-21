# Ownership

This file owns the authenticity binding contract for Payments `intake/validation`. The planned target `src/intake/validation/authenticity_binding.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 1072.

Exact owning design pin: [rust/crates/domains/payments/PAYMENTS-DESIGN.md:1072](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L1072).

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Carry authenticity binding with the exact named intake / validation record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

**File-specific invariant:** Authenticity reference descriptor retains supplied verifier-result pointer and original source record edition; interface does not parse credentials or verify financial outcome.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
authenticity binding
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible authenticity binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two hypothetical intake rows share display title, one has supplied result pointer and one missing; catalogue distinguishes coverage without verification or payment.

Original acceptance trace: `rust/crates/domains/payments/PAYMENTS-ACCEPTANCE-158.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
