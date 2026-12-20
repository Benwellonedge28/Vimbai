<!-- Analytics module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the integration / analytics module surface contract for Costing `integration/analytics`. Planned target `src/integration/analytics/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 2726. The pinned owner design declares `src/integration/analytics/mod.rs` at line 2726.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Caller verifies the owning boundary and maps evidence explicitly; no simulated success is written to actual financial results. Analytics owns aggregates and insights; sampling and missing evidence must survive the handoff. Declare only these mapped child interfaces: `analytical_evidence.rs`, `costing_dataset.rs`, `costing_metric_descriptor.rs`. Registration does not execute work. Verify these unchanged named child design contracts: `analytical_evidence.rs`, `costing_dataset.rs`, `costing_metric_descriptor.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
qualified costing snapshot
   ↓
Analytics module composition
   ↓
Analytics dataset input
~~~

# Scalability

No semantic limit is imposed on legitimate integration / analytics module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceUnqualified`, `ReceiptMissing`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `Scope`, `SourceOwner`, `ReferenceKind`, `SourceRevision`, `EvidenceStatus`, `DecisionOwner`, `OriginalOperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Show that source permission and evidence are evaluated independently; same amount under a different object and missing independently durable receipt both fail confirmation. Exercise `analytical_evidence.rs`, `costing_dataset.rs`, `costing_metric_descriptor.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
