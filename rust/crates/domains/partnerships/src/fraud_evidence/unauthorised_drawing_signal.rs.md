# Ownership

This file owns the unauthorised drawing signal contract for Partnerships `fraud_evidence`. The planned target `src/fraud_evidence/unauthorised_drawing_signal.rs` appears in the [pinned master](../../PARTNERSHIPS-DESIGN.md) at source line 2030.

Exact owning design pin: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:2030](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L2030).

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Release requires current access and approved edition; suspicion is an observation, not proof. Sign-off, publication, recipient delivery and legal compliance do not imply one another. For unauthorised drawing signal, pin the fraud evidence record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

**File-specific invariant:** A separately reported discrepancy about ordinary drawing-record review status carries original report identity and approval reference, not guilt or a financial reversal.

# Integration

```text
authorized partner and supporting evidence
   ↓
unauthorised drawing signal
   ↓
scoped review, reporting and oversight
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible unauthorised drawing signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnverified`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `scope`, `case_evidence_ref`, `approval_ref`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P07](../../PARTNERSHIPS-ACCEPTANCE-165.md#p07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Drawing record D has missing review metadata; later note references another drawing E. Reader preserves D unresolved and E separate without financial effect.

Original acceptance trace: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p07`. This is design qualification only; execution and owner acceptance remain NotRun.
