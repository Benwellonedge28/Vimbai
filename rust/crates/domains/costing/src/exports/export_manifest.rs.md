<!-- Costing export manifest contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the export manifest contract for Costing `exports`. Planned target `src/exports/export_manifest.rs` appears in the pinned master at source line 3270.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Match qualified identities, currency and exact amounts, not totals alone. Handoffs carry evidence status with immutable source provenance. A costing receipt is not an Accounting recognition decision or Ledger Services durable receipt. Export manifest maps scoped identities by explicit revision, preserves originals and rejects ambiguous or lossy conversion.

# Integration

~~~text
source domain owners and Ledger Services
   ↓
Costing export manifest contract
   ↓
accounting handoff, reviewers and consumers
~~~

# Scalability

No semantic limit is imposed on legitimate export manifest inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ReferenceMismatch`, `ImportAmbiguous`, `ReceiptMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceOwner`, `ScopedReference`, `Revision`, `Amount`, `MapEdition`, `EvidenceStatus`, `LedgerReceiptRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two sources of the same exact value linked to different jobs do not reconcile. A validated cost candidate without the owner’s durable receipt remains unposted. Separate synthetic fixture: Start a pinned export manifest read, then revoke the synthetic Book grant before the next page. Subsequent output contains no protected values and is not labelled complete.


## Placement boundary clarification (NotRun)

A costing-export manifest describes the pinned register edition, expected component identities and artifact coverage independently of posting or delivery. This is an inert local design contract; no live data transfer, real disclosure, grant evaluation, owner mutation, or external action is specified by this clarification.

Historical named case: [R](../../COSTING-ACCEPTANCE-149.md#r) remains NotRun and is retained as complementary acceptance context.

Proposed local fixture (NotRun): A local manifest expects component IDs A and B but only A is represented; preserve incomplete coverage even if aggregate value matches.
