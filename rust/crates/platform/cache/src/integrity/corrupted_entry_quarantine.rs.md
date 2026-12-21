<!-- Corrupted Entry Quarantine completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the corrupted entry quarantine contract for Cache `integrity`. The pinned owner design declares `src/integrity/corrupted_entry_quarantine.rs` at line 2291.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For corrupted entry quarantine, link the integrity record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Corrupted Entry Quarantine completeness evidence
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible corrupted entry quarantine work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A cached paid or entitled label remains after owner revocation. Refuse protected action and read; a lookup for confirmed settlement uses owner records, not cache. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `evidence_kind`, `source_ref`, `policy_edition` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
