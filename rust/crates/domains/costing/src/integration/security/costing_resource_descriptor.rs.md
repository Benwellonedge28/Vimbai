<!-- Costing costing resource descriptor contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the costing resource descriptor contract for Costing `integration/security`. Planned target `src/integration/security/costing_resource_descriptor.rs` appears in the pinned master at source line 2696.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Caller verifies the owning boundary and maps evidence explicitly; no simulated success is written to actual financial results. Costing cannot mint grants. Validate current authority before effect and on resumption; minimize scoped evidence. Carry costing resource descriptor as a typed input or output of the declared integration / security contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
current scope and authorized evidence policy
   ↓
Costing costing resource descriptor contract
   ↓
protected Costing effect or disclosure
~~~

# Scalability

No semantic limit is imposed on legitimate costing resource descriptor inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceUnqualified`, `ReceiptMissing`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `Scope`, `SourceOwner`, `ReferenceKind`, `SourceRevision`, `EvidenceStatus`, `DecisionOwner`, `OriginalOperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Show that source permission and evidence are evaluated independently; same amount under a different object and missing independently durable receipt both fail confirmation. Separate synthetic fixture: Compare an explicit exact zero costing resource descriptor from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
