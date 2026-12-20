<!-- Costing allocation audit reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the allocation audit reference contract for Costing `integration/audit`. Planned target `src/integration/audit/allocation_audit_reference.rs` appears in the pinned master at source line 2691.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Caller verifies the owning boundary and maps evidence explicitly; no simulated success is written to actual financial results. Integrity and source receipts are not assurance findings; approval and independence remain with Audit. Allocation audit reference binds the authoritative owner, stable source ID and exact revision. Keep unqualified, provisional and durable evidence distinct.

# Integration

~~~text
scoped costing evidence
   ↓
Costing allocation audit reference contract
   ↓
Audit assurance intake
~~~

# Scalability

No semantic limit is imposed on legitimate allocation audit reference inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceUnqualified`, `ReceiptMissing`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `Scope`, `SourceOwner`, `ReferenceKind`, `SourceRevision`, `EvidenceStatus`, `DecisionOwner`, `OriginalOperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Show that source permission and evidence are evaluated independently; same amount under a different object and missing independently durable receipt both fail confirmation. Separate synthetic fixture: Reuse the display label of allocation audit reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
