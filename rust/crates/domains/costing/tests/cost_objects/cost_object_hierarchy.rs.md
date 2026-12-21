<!-- Cost Object Hierarchy; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned cost object hierarchy verification for Costing `tests/cost_objects`. Planned target `tests/cost_objects/cost_object_hierarchy.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3739. The pinned owner design declares `tests/cost_objects/cost_object_hierarchy.rs` at line 3739.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

A cost object has an immutable identity within tenant and Book. A change of label, owner descriptor or hierarchy does not rewrite past transactions. A reference to a domain object grants neither access nor authority over that object. Carry cost object hierarchy as a typed input or output of the declared tests / cost objects contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
scope and object registry
   ↓
Cost Object Hierarchy
   ↓
costing command and read services
~~~

# Scalability

No semantic limit is imposed on legitimate cost object hierarchy inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnknownObject`, `AmbiguousIdentity`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `BookId`, `ObjectId`, `Revision`, `ValidFrom`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Rename an object after an accepted capture, then replay the original capture. The prior snapshot still points to the original revision; an equal label in another Book never resolves to it. For the cost object hierarchy boundary, assert the named invariant without changing owner state; record missing coverage separately.
