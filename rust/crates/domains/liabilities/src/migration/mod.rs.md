<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `decimal_conversion.rs`, `duplicate_resolution.rs`, `historical_import.rs`, `legacy_debt.rs`, `legacy_leases.rs`, `legacy_payables.rs`, `legacy_provisions.rs`, `migration_validation.rs`, `opening_obligations.rs`. The pinned owner design declares `src/migration/mod.rs` at line 856.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`decimal_conversion`, `duplicate_resolution`, `historical_import`, `legacy_debt`, `legacy_leases`, `legacy_payables`, `legacy_provisions`, `migration_validation`, `opening_obligations`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `decimal_conversion.rs`, `duplicate_resolution.rs`, `historical_import.rs`, `legacy_debt.rs`, `legacy_leases.rs`, `legacy_payables.rs`, `legacy_provisions.rs`, `migration_validation.rs`, `opening_obligations.rs`. Importing the group dispatches no work.

# Integration

~~~text
Legacy Treasury, Payables, Assets and Accounting records
   ↓
Src Migration module boundary
   ↓
Liability migration gate
~~~

# Scalability

No semantic limit is imposed on valid migration records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by pinned source and stable mapping ID, then recorded fixture seed. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stage all migrations and test data away from live data; validate matched receipts before separate controlled activation.

# Errors

Use typed outcomes for FixtureInvalid / ActivationBlocked / AmbiguousMapping / NotRun. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `legacy_ref`, `target_ref`, `source_rev`, `mapping_rev`, `checkpoint`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Migration and regression (NotRun). Maintain exact Treasury legacy API shapes, including historically lossy display conversions, without accepting binary float as authoritative money. Import equal row counts and exact total but swap two unrelated supplier IDs; refuse migration activation. Use receipt-level comparisons and maintain all original lineage. Benchmarks measure seeded scale and correctness without artificial business caps. In a synthetic composition fixture, import each previously qualified child (`decimal_conversion.rs`, `duplicate_resolution.rs`, `historical_import.rs`, `legacy_debt.rs`, `legacy_leases.rs`, `legacy_payables.rs`, `legacy_provisions.rs`, `migration_validation.rs`, `opening_obligations.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
