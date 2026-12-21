# Ownership

This file owns the planned legacy price reduction verification for Costing `tests/migration`. Planned target `tests/migration/legacy_price_reduction.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at pinned source line 3834.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Cutover compares identities, ownership, exact currency/amount, related records and source histories; equal counts and totals cannot override an ambiguous relationship. Keep legacy readers while unresolved records remain. Legacy price reduction maps scoped identities by explicit revision, preserves originals and rejects ambiguous or lossy conversion.

Preserve prior quoted price and authorized range of price reduction; do not reprice an issued record from current model during migration.

# Integration

```text
legacy records and scoped source evidence
   ↓
legacy price reduction
   ↓
candidate qualification and cutover owners
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate legacy price reduction inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MigrationBlocked`, `LegacyBasisUnknown`, `RelationshipMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `LegacyId`, `LegacyRevision`, `Scope`, `MappingId`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationState`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Migrate list USD100, quote USD90 revision Q1. Current projection minimum USD92 does not overwrite old Q1; absent original approval keeps migration review open.

Original acceptance context: Use [V](../../COSTING-ACCEPTANCE-149.md#v) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
