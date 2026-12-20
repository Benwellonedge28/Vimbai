<!-- Src Cost Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named cost reconciliation module interfaces, including `allocation_reconciliation.rs`, `asset_cost_reconciliation.rs`, `cost_pool_reconciliation.rs`, `cost_reconciliation.rs`, `intercompany_reconciliation.rs`, `inventory_cost_reconciliation.rs`, `ledger_cost_reconciliation.rs`, `management_financial_cost_bridge.rs`, `payroll_cost_reconciliation.rs`, `reconciliation_difference.rs`, `reconciliation_evidence.rs`, `reconciliation_scope.rs`, `source_cost_reconciliation.rs`, `unresolved_difference.rs`, `work_in_progress_reconciliation.rs`. The pinned owner design declares `src/cost_reconciliation/mod.rs` at line 2256.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Match qualified identities, currency and exact amounts, not totals alone. Handoffs carry evidence status with immutable source provenance. A costing receipt is not an Accounting recognition decision or Ledger Services durable receipt. Declare only these mapped child interfaces: `allocation_reconciliation.rs`, `asset_cost_reconciliation.rs`, `cost_pool_reconciliation.rs`, `cost_reconciliation.rs`, `intercompany_reconciliation.rs`, `inventory_cost_reconciliation.rs`, `ledger_cost_reconciliation.rs`, `management_financial_cost_bridge.rs`, `payroll_cost_reconciliation.rs`, `reconciliation_difference.rs`, `reconciliation_evidence.rs`, `reconciliation_scope.rs`, `source_cost_reconciliation.rs`, `unresolved_difference.rs`, `work_in_progress_reconciliation.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `allocation_reconciliation.rs`, `asset_cost_reconciliation.rs`, `cost_pool_reconciliation.rs`, `cost_reconciliation.rs`, `intercompany_reconciliation.rs`, `inventory_cost_reconciliation.rs`, `ledger_cost_reconciliation.rs`, `management_financial_cost_bridge.rs`, `payroll_cost_reconciliation.rs`, `reconciliation_difference.rs`, `reconciliation_evidence.rs`, `reconciliation_scope.rs`, `source_cost_reconciliation.rs`, `unresolved_difference.rs`, `work_in_progress_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
source domain owners and Ledger Services
   ↓
Src Cost Reconciliation module boundary
   ↓
accounting handoff, reviewers and consumers
~~~

# Scalability

No semantic limit is imposed on legitimate cost reconciliation module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ReferenceMismatch`, `ImportAmbiguous`, `ReceiptMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceOwner`, `ScopedReference`, `Revision`, `Amount`, `MapEdition`, `EvidenceStatus`, `LedgerReceiptRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two sources of the same exact value linked to different jobs do not reconcile. A validated cost candidate without the owner’s durable receipt remains unposted. In a synthetic composition fixture, import each previously qualified child (`allocation_reconciliation.rs`, `asset_cost_reconciliation.rs`, `cost_pool_reconciliation.rs`, `cost_reconciliation.rs`, `intercompany_reconciliation.rs`, `inventory_cost_reconciliation.rs`, `ledger_cost_reconciliation.rs`, `management_financial_cost_bridge.rs`, `payroll_cost_reconciliation.rs`, `reconciliation_difference.rs`, `reconciliation_evidence.rs`, `reconciliation_scope.rs`, `source_cost_reconciliation.rs`, `unresolved_difference.rs`, `work_in_progress_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
