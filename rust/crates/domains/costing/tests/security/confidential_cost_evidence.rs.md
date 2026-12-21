<!-- Confidential Cost Evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned confidential cost evidence verification for Costing `tests/security`. Planned target `tests/security/confidential_cost_evidence.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3802. The pinned owner design declares `tests/security/confidential_cost_evidence.rs` at line 3802.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Caller verifies the owning boundary and maps evidence explicitly; no simulated success is written to actual financial results. Confidential cost evidence binds the authoritative owner, stable source ID and exact revision. Keep unqualified, provisional and durable evidence distinct.

# Integration

~~~text
independent scoped owner facts
   ↓
Confidential Cost Evidence
   ↓
qualified boundary review
~~~

# Scalability

No semantic limit is imposed on legitimate confidential cost evidence inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceUnqualified`, `ReceiptMissing`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `Scope`, `SourceOwner`, `ReferenceKind`, `SourceRevision`, `EvidenceStatus`, `DecisionOwner`, `OriginalOperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Show that source permission and evidence are evaluated independently; same amount under a different object and missing independently durable receipt both fail confirmation. For the confidential cost evidence boundary, assert the named invariant without changing owner state; record missing coverage separately.
