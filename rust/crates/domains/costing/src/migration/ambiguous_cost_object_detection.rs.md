<!-- Costing ambiguous cost object detection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the ambiguous cost object detection contract for Costing `migration`. Planned target `src/migration/ambiguous_cost_object_detection.rs` appears in the pinned master at source line 3291.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Cutover compares identities, ownership, exact currency/amount, related records and source histories; equal counts and totals cannot override an ambiguous relationship. Keep legacy readers while unresolved records remain. Carry ambiguous cost object detection as a typed input or output of the declared migration contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
legacy records and scoped source evidence
   ↓
Costing ambiguous cost object detection contract
   ↓
candidate qualification and cutover owners
~~~

# Scalability

No semantic limit is imposed on legitimate ambiguous cost object detection inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MigrationBlocked`, `LegacyBasisUnknown`, `RelationshipMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `LegacyId`, `LegacyRevision`, `Scope`, `MappingId`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationState`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two migrated jobs show equal aggregate values but swapped source references. Cutover blocks; old readers remain usable and no effects are recreated. Separate synthetic fixture: Compare an explicit exact zero ambiguous cost object detection from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
