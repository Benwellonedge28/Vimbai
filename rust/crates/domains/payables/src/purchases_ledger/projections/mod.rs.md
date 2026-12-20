<!-- Src Purchases Ledger Projections module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named projections module interfaces, including `committed_transaction_binding.rs`, `creditor_balance_projection.rs`, `creditor_history_projection.rs`, `projection_checkpoint.rs`, `projection_freshness.rs`, `projection_rebuild.rs`. The pinned owner design declares `src/purchases_ledger/projections/mod.rs` at line 597.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep creditor and obligation identity separate from names, payee instructions and source documents. Preserve original signed movement history; use qualified source evidence for open amounts and never infer a payable from dispatch or a purchase order alone. Expose declared child interfaces: `committed_transaction_binding.rs`, `creditor_balance_projection.rs`, `creditor_history_projection.rs`, `projection_checkpoint.rs`, `projection_freshness.rs`, `projection_rebuild.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `committed_transaction_binding.rs`, `creditor_balance_projection.rs`, `creditor_history_projection.rs`, `projection_checkpoint.rs`, `projection_freshness.rs`, `projection_rebuild.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified supplier, obligation and original document evidence
   ↓
Src Purchases Ledger Projections module boundary
   ↓
scoped open payables and controls
~~~

# Scalability

No semantic limit is imposed on eligible purchases ledger / projections module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `ObligationDuplicate`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CreditorId`, `ObligationId`, `SourceDocumentRef`, `BookScope`, `SourceRevision`, `Currency`, `Amount`, `DueBasis`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct. In a synthetic composition fixture, import each previously qualified child (`committed_transaction_binding.rs`, `creditor_balance_projection.rs`, `creditor_history_projection.rs`, `projection_checkpoint.rs`, `projection_freshness.rs`, `projection_rebuild.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
