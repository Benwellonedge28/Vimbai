<!-- Costing responsibility history contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the responsibility history contract for Costing `responsibility_centres`. Planned target `src/responsibility_centres/responsibility_history.rs` appears in the pinned master at source line 639.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

A cost object has an immutable identity within tenant and Book. A change of label, owner descriptor or hierarchy does not rewrite past transactions. A reference to a domain object grants neither access nor authority over that object. Responsibility history binds the authoritative owner, stable source ID and exact revision. Keep unqualified, provisional and durable evidence distinct.

# Integration

~~~text
scope and object registry
   ↓
Costing responsibility history contract
   ↓
costing command and read services
~~~

# Scalability

No semantic limit is imposed on legitimate responsibility history inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnknownObject`, `AmbiguousIdentity`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `BookId`, `ObjectId`, `Revision`, `ValidFrom`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Rename an object after an accepted capture, then replay the original capture. The prior snapshot still points to the original revision; an equal label in another Book never resolves to it. Separate synthetic fixture: For responsibility history, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
