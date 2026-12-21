# Ownership

This file owns the error contract for Costing `src`. Planned target `src/error.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 313.

Exact planned placement: [pinned master](../COSTING-DESIGN.md) at source line 313; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

A cost object has an immutable identity within tenant and Book. A change of label, owner descriptor or hierarchy does not rewrite past transactions. A reference to a domain object grants neither access nor authority over that object. Preserve stable codes for invalid input, scope denial, stale version and unresolved effect; redact sensitive evidence from messages.

Reconciliation rule: Cost-object lookup error uses typed stable identity rather than matching a label; UnknownObject and AmbiguousIdentity outcomes remain distinct from a qualified exact zero result.

# Integration

```text
scope and object registry
   ↓
error
   ↓
costing command and read services
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate error inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnknownObject`, `AmbiguousIdentity`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `BookId`, `ObjectId`, `Revision`, `ValidFrom`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Read two synthetic cost object records with label X but different stable IDs and scope; missing ID returns UnknownObject, label-only ambiguous lookup returns AmbiguousIdentity, and a qualified object with observed exact zero is not an error.

Use [B](../COSTING-ACCEPTANCE-149.md#b) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
