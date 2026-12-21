<!-- Costing cost reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the cost reconciliation contract for Costing `cost_reconciliation`. Planned target `src/cost_reconciliation/cost_reconciliation.rs` appears in the pinned master at source line 2257.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Match qualified identities, currency and exact amounts, not totals alone. Handoffs carry evidence status with immutable source provenance. A costing receipt is not an Accounting recognition decision or Ledger Services durable receipt. Cost reconciliation compares individual source links, signed amounts (in the same currency), domains and editions. Report incomplete lineage and any residual explicitly.

# Integration

~~~text
source domain owners and Ledger Services
   ↓
Costing cost reconciliation contract
   ↓
accounting handoff, reviewers and consumers
~~~

# Scalability

No semantic limit is imposed on legitimate cost reconciliation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ReferenceMismatch`, `ImportAmbiguous`, `ReceiptMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceOwner`, `ScopedReference`, `Revision`, `Amount`, `MapEdition`, `EvidenceStatus`, `LedgerReceiptRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two sources of the same exact value linked to different jobs do not reconcile. A validated cost candidate without the owner’s durable receipt remains unposted. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for cost reconciliation from another Book or owner revision. The current cost reconciliation evidence must not qualify, even with equal values; neither record is rewritten.
