<!-- Assets reserve reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reserve reconciliation contract for Assets `reconciliation`. The planned target `src/reconciliation/reserve_reconciliation.rs` appears in the pinned master at source line 753.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Separate service status and estimated measurement from an independent Posting receipt. Disclosures must be approved and match correct scope and cutoff. For reserve reconciliation, preserve exact amount/currency and distinguish decision, independent observed settlement and qualified posting. Match owner receipt to original operation before changing verified outcome.

# Integration

~~~text
verified asset records and scoped Accounting references
   ↓
Assets reserve reconciliation contract
   ↓
ledger receipt qualification and authorized reporting
~~~

# Scalability

No semantic limit is imposed on eligible reserve reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PostingUnresolved`, `ScopeDenied`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_revision`, `evidence_ref`, `recognition_ref`, `posting_receipt_ref`, `cutoff`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A physically accepted asset and matching journal text have no durable receipt. It appears in the asset register, not as a confirmed posting. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for reserve reconciliation from another Book or owner revision. The current reserve reconciliation evidence must not qualify, even with equal values; neither record is rewritten.
