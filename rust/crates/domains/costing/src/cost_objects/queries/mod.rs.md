<!-- Src Cost Objects Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `cost_object_history.rs`, `cost_object_query.rs`, `cost_object_search.rs`. The pinned owner design declares `src/cost_objects/queries/mod.rs` at line 522.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A cost object has an immutable identity within tenant and Book. A change of label, owner descriptor or hierarchy does not rewrite past transactions. A reference to a domain object grants neither access nor authority over that object. Declare only these mapped child interfaces: `cost_object_history.rs`, `cost_object_query.rs`, `cost_object_search.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `cost_object_history.rs`, `cost_object_query.rs`, `cost_object_search.rs`. Importing the group dispatches no work.

# Integration

~~~text
scope and object registry
   ↓
Src Cost Objects Queries module boundary
   ↓
costing command and read services
~~~

# Scalability

No semantic limit is imposed on legitimate cost objects / queries module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnknownObject`, `AmbiguousIdentity`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `BookId`, `ObjectId`, `Revision`, `ValidFrom`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Rename an object after an accepted capture, then replay the original capture. The prior snapshot still points to the original revision; an equal label in another Book never resolves to it. In a synthetic composition fixture, import each previously qualified child (`cost_object_history.rs`, `cost_object_query.rs`, `cost_object_search.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
