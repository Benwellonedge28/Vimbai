# Ownership

This file owns the fraud evidence module surface contract for Npo `fraud_evidence`. The planned target `src/fraud_evidence/mod.rs` appears in the [pinned master](../../NPO-DESIGN.md) at source line 1940.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1940](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1940).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. Expose the mapped local interfaces: `altered_impact_evidence_signal.rs`, `conflicting_allocation_signal.rs`, `duplicate_beneficiary_signal.rs`, `duplicate_donation_signal.rs`, `duplicate_grant_claim_signal.rs`, `duplicate_receipt_signal.rs`, `grant_overclaim_signal.rs`, `incident_binding.rs`, `related_party_signal.rs`, `restricted_fund_misuse_signal.rs`, `risk_escalation_binding.rs`, `unsupported_expenditure_signal.rs`. Merely importing the module performs no persistence, notification or payment.

**File-specific invariant:** Compose independently attributed charity record review metadata and distinguish each observation, exact source version and independent finding status. Direct owner-local child contracts: `altered_impact_evidence_signal.rs.md`, `conflicting_allocation_signal.rs.md`, `duplicate_beneficiary_signal.rs.md`, `duplicate_donation_signal.rs.md`, `duplicate_grant_claim_signal.rs.md`, `duplicate_receipt_signal.rs.md`, `grant_overclaim_signal.rs.md`, `incident_binding.rs.md`, `related_party_signal.rs.md`, `restricted_fund_misuse_signal.rs.md`, `risk_escalation_binding.rs.md`, `unsupported_expenditure_signal.rs.md`.

# Integration

```text
scoped immutable source and approved recovery evidence
   ↓
fraud evidence module surface
   ↓
authorized export or recovered reconciliation
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible fraud evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Facade reads a reported receipt discrepancy and a fund-use note without review. Both remain unresolved with distinct references; importing does not create funds or execute follow-up.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n07`. This is design qualification only; execution and owner acceptance remain NotRun.
