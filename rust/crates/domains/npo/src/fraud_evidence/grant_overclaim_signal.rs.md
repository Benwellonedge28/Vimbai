# Ownership

This file owns the grant overclaim signal contract for Npo `fraud_evidence`. The planned target `src/fraud_evidence/grant_overclaim_signal.rs` appears in the [pinned master](../../NPO-DESIGN.md) at source line 1947.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1947](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1947).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. For grant overclaim signal, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible.

**File-specific invariant:** An externally issued claim-coverage discrepancy review record links the exact claim, grant restriction edition and evidence references, not a liability judgment.

# Integration

```text
scoped immutable source and approved recovery evidence
   ↓
grant overclaim signal
   ↓
authorized export or recovered reconciliation
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible grant overclaim signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationLinkMismatch`, `StaleWriter`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N07](../../NPO-ACCEPTANCE-165.md#n07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A synthetic claim note references grant revision G1, current G2 differs. Reader retains note against G1 and G2 coverage unknown, no financial action.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n07`. This is design qualification only; execution and owner acceptance remain NotRun.
