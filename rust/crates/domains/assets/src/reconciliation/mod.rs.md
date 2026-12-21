<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `component_reconciliation.rs`, `correction_proposal.rs`, `discrepancy.rs`, `movement_reconciliation.rs`, `physical_reconciliation.rs`, `register_to_ledger.rs`, `reserve_reconciliation.rs`, `schedule_reconciliation.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 749.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate service status and estimated measurement from an independent Posting receipt. Disclosures must be approved and match correct scope and cutoff. Expose the mapped local interfaces: `component_reconciliation.rs`, `correction_proposal.rs`, `discrepancy.rs`, `movement_reconciliation.rs`, `physical_reconciliation.rs`, `register_to_ledger.rs`, `reserve_reconciliation.rs`, `schedule_reconciliation.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `component_reconciliation.rs`, `correction_proposal.rs`, `discrepancy.rs`, `movement_reconciliation.rs`, `physical_reconciliation.rs`, `register_to_ledger.rs`, `reserve_reconciliation.rs`, `schedule_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified asset records and scoped Accounting references
   ↓
Src Reconciliation module boundary
   ↓
ledger receipt qualification and authorized reporting
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PostingUnresolved`, `ScopeDenied`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_revision`, `evidence_ref`, `recognition_ref`, `posting_receipt_ref`, `cutoff`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A physically accepted asset and matching journal text have no durable receipt. It appears in the asset register, not as a confirmed posting. In a synthetic composition fixture, import each previously qualified child (`component_reconciliation.rs`, `correction_proposal.rs`, `discrepancy.rs`, `movement_reconciliation.rs`, `physical_reconciliation.rs`, `register_to_ledger.rs`, `reserve_reconciliation.rs`, `schedule_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
