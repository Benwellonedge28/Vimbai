<!-- Costing cost rate import contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the cost rate import contract for Costing `imports`. Planned target `src/imports/cost_rate_import.rs` appears in the pinned master at source line 3253.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Match qualified identities, currency and exact amounts, not totals alone. Handoffs carry evidence status with immutable source provenance. A costing receipt is not an Accounting recognition decision or Ledger Services durable receipt. Cost rate import carries numerator and denominator evidence and units whenever a ratio is involved. An absent or zero denominator must not silently produce zero.

# Integration

~~~text
source domain owners and Ledger Services
   ↓
Costing cost rate import contract
   ↓
accounting handoff, reviewers and consumers
~~~

# Scalability

No semantic limit is imposed on legitimate cost rate import inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ReferenceMismatch`, `ImportAmbiguous`, `ReceiptMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceOwner`, `ScopedReference`, `Revision`, `Amount`, `MapEdition`, `EvidenceStatus`, `LedgerReceiptRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two sources of the same exact value linked to different jobs do not reconcile. A validated cost candidate without the owner’s durable receipt remains unposted. Separate synthetic fixture: Compare an explicit exact zero cost rate import from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.


## Placement boundary clarification (NotRun)

A cost rate import stages source numerator, denominator evidence and explicit units without approving cost rates or substituting unknown denominator. This is an inert local design contract; no live data transfer, real disclosure, grant evaluation, owner mutation, or external action is specified by this clarification.

Historical named case: [R](../../COSTING-ACCEPTANCE-149.md#r) remains NotRun and is retained as complementary acceptance context.

Proposed local fixture (NotRun): An inert rate fixture carries 12 and denominator 3 in named units; another omits denominator. Preserve both and classify the latter incomplete without calculating a verified rate.
