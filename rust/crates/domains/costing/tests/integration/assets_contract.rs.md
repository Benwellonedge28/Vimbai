# Ownership

This file owns the planned assets contract verification for Costing `tests/integration`. Planned target `tests/integration/assets_contract.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at pinned source line 3823.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Caller verifies the owning boundary and maps evidence explicitly; no simulated success is written to actual financial results. Carry assets contract as a typed input or output of the declared tests / integration contract; do not infer it from a shared label, zero or unrelated owner status.

Import verified asset depreciation basis by asset identity and period, without claiming asset retirement or validating lifecycle state.

# Integration

```text
independent scoped owner facts
   ↓
assets contract
   ↓
qualified boundary review
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate assets contract inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceUnqualified`, `ReceiptMissing`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `Scope`, `SourceOwner`, `ReferenceKind`, `SourceRevision`, `EvidenceStatus`, `DecisionOwner`, `OriginalOperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Record USD4 approved depreciation for asset A1 as eligible cost. Offer same USD4 from A2 and reject substitution without changing either asset record.

Original acceptance context: Use [Z](../../COSTING-ACCEPTANCE-149.md#z) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
