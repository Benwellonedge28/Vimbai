<!-- Integrity / metadata integrity; planned design only, no implementation claimed. -->

# Ownership

This file owns the metadata integrity contract for Cache `integrity`. The planned target `src/integrity/metadata_integrity.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2285.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For metadata integrity, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Integrity / metadata integrity
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible metadata integrity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/integrity/metadata_integrity.rs, use an isolated fixture for this contract: For metadata integrity, preserve precise evidence ownership and scope, and sanitize observations. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
