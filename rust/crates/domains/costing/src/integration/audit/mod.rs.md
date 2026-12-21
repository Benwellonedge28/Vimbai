<!-- Src Integration Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named audit module interfaces, including `allocation_audit_reference.rs`, `costing_assurance_reference.rs`, `costing_evidence_reference.rs`. The pinned owner design declares `src/integration/audit/mod.rs` at line 2689.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Caller verifies the owning boundary and maps evidence explicitly; no simulated success is written to actual financial results. Integrity and source receipts are not assurance findings; approval and independence remain with Audit. Declare only these mapped child interfaces: `allocation_audit_reference.rs`, `costing_assurance_reference.rs`, `costing_evidence_reference.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `allocation_audit_reference.rs`, `costing_assurance_reference.rs`, `costing_evidence_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped costing evidence
   ↓
Src Integration Audit module boundary
   ↓
Audit assurance intake
~~~

# Scalability

No semantic limit is imposed on legitimate integration / audit module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceUnqualified`, `ReceiptMissing`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `Scope`, `SourceOwner`, `ReferenceKind`, `SourceRevision`, `EvidenceStatus`, `DecisionOwner`, `OriginalOperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Show that source permission and evidence are evaluated independently; same amount under a different object and missing independently durable receipt both fail confirmation. In a synthetic composition fixture, import each previously qualified child (`allocation_audit_reference.rs`, `costing_assurance_reference.rs`, `costing_evidence_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
