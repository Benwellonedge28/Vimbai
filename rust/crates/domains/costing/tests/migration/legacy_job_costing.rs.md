<!-- Legacy Job Costing evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned legacy job costing verification for Costing `tests/migration`. Planned target `tests/migration/legacy_job_costing.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3832. The pinned owner design declares `tests/migration/legacy_job_costing.rs` at line 3832.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Cutover compares identities, ownership, exact currency/amount, related records and source histories; equal counts and totals cannot override an ambiguous relationship. Keep legacy readers while unresolved records remain. Legacy job costing maps scoped identities by explicit revision, preserves originals and rejects ambiguous or lossy conversion.

# Integration

~~~text
legacy records and scoped source evidence
   ↓
Legacy Job Costing evidence boundary
   ↓
candidate qualification and cutover owners
~~~

# Scalability

No semantic limit is imposed on legitimate legacy job costing inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MigrationBlocked`, `LegacyBasisUnknown`, `RelationshipMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `LegacyId`, `LegacyRevision`, `Scope`, `MappingId`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationState`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** Two migrated jobs show equal aggregate values but swapped source references. Cutover blocks; old readers remain usable and no effects are recreated. At the legacy job costing boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Legacy job costing maps scoped identities by explicit revision, preserves originals and rejects ambiguous or lossy conversion. Compare the independent source result, not an inferred write.
