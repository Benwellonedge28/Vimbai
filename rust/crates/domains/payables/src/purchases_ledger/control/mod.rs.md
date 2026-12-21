<!-- Src Purchases Ledger Control interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `control_account_binding.rs`, `control_account_reference.rs`, `control_account_summary.rs`, `control_reconciliation.rs`, `movement_summary.rs`, `subledger_position.rs`. The pinned owner design declares `src/purchases_ledger/control/mod.rs` at line 588.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep creditor and obligation identity separate from names, payee instructions and source documents. Preserve original signed movement history; use qualified source evidence for open amounts and never infer a payable from dispatch or a purchase order alone. Expose declared child interfaces: `control_account_binding.rs`, `control_account_reference.rs`, `control_account_summary.rs`, `control_reconciliation.rs`, `movement_summary.rs`, `subledger_position.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `control_account_binding.rs`, `control_account_reference.rs`, `control_account_summary.rs`, `control_reconciliation.rs`, `movement_summary.rs`, `subledger_position.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified supplier, obligation and original document evidence
   ↓
Src Purchases Ledger Control interface composition
   ↓
scoped open payables and controls
~~~

# Scalability

No semantic limit is imposed on eligible purchases ledger / control module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `ObligationDuplicate`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CreditorId`, `ObligationId`, `SourceDocumentRef`, `BookScope`, `SourceRevision`, `Currency`, `Amount`, `DueBasis`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct. For this module, compare closure over `control_account_binding.rs`, `control_account_reference.rs`, `control_account_summary.rs`, `control_reconciliation.rs`, `movement_summary.rs`, `subledger_position.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
