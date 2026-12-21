<!-- Costing capacity validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the capacity validation contract for Costing `validation`. Planned target `src/validation/capacity_validation.rs` appears in the pinned master at source line 2929.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Cutover compares identities, ownership, exact currency/amount, related records and source histories; equal counts and totals cannot override an ambiguous relationship. Keep legacy readers while unresolved records remain. Capacity validation carries numerator and denominator evidence and units whenever a ratio is involved. An absent or zero denominator must not silently produce zero.

# Integration

~~~text
legacy records and scoped source evidence
   ↓
Costing capacity validation contract
   ↓
candidate qualification and cutover owners
~~~

# Scalability

No semantic limit is imposed on legitimate capacity validation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MigrationBlocked`, `LegacyBasisUnknown`, `RelationshipMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `LegacyId`, `LegacyRevision`, `Scope`, `MappingId`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationState`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two migrated jobs show equal aggregate values but swapped source references. Cutover blocks; old readers remain usable and no effects are recreated. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for capacity validation from another Book or owner revision. The current capacity validation evidence must not qualify, even with equal values; neither record is rewritten.
