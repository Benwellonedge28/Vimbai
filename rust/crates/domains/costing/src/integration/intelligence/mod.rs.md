# Ownership

This file owns the integration / intelligence module surface contract for Costing `integration/intelligence`. Planned target `src/integration/intelligence/mod.rs` appears in the [pinned master](../../../COSTING-DESIGN.md) at source line 2701.

Exact repository placement verified against pinned master line 2701; planned design only, not implementation evidence.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Caller verifies the owning boundary and maps evidence explicitly; no simulated success is written to actual financial results. An anomaly or reduction suggestion cannot mutate source records or authorize action. Declare only these mapped child interfaces: `cost_anomaly.rs`, `cost_reduction_opportunity.rs`, `cost_signal.rs`, `recommendation_evidence.rs`. Registration does not execute work.

Reconciliation rule: Cost signals, anomalies, candidate savings and recommendation evidence remain distinct from booked cost. Direct owner-local children: cost_signal.rs, cost_anomaly.rs, cost_reduction_opportunity.rs, recommendation_evidence.rs.

# Integration

```text
qualified Costing analysis signals
   ↓
integration / intelligence module surface
   ↓
decision-support review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate integration / intelligence module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceUnqualified`, `ReceiptMissing`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `Scope`, `SourceOwner`, `ReferenceKind`, `SourceRevision`, `EvidenceStatus`, `DecisionOwner`, `OriginalOperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A historical cost anomaly and a proposed reduction of USD 12 share a job reference; neither changes actual cost until the owner independently confirms.

Use [Z](../../../COSTING-ACCEPTANCE-149.md#z) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
