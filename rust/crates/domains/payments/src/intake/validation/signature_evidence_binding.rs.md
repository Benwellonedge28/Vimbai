# Ownership

This file owns the signature evidence binding contract for Payments `intake/validation`. The planned target `src/intake/validation/signature_evidence_binding.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 1073.

Exact owning design pin: [rust/crates/domains/payments/PAYMENTS-DESIGN.md:1073](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L1073).

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Signature evidence binding carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

**File-specific invariant:** Signature evidence descriptor stores supplied opaque witness/verification reference and exact source revision, not raw signatures or verification operation.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
signature evidence binding
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible signature evidence binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two mock intake observations use same title but distinct revision IDs, one lacks supplied signature-evidence pointer. Reader keeps statuses with no real signature processing.

Original acceptance trace: `rust/crates/domains/payments/PAYMENTS-ACCEPTANCE-158.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
