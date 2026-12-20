<!-- Computation / computation cost binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the computation cost binding contract for Cache `computation`. The planned target `src/computation/computation_cost_binding.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1546.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected or external action runs here.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For computation cost binding, link the computation record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. A derived cache record never replaces source authority. Unknown, stale and absent are not verified zero.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Computation / computation cost binding
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible computation cost binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for computation cost binding, link the computation record to its original source edition, scope and cutoff. Keep count and display label identical while replacing one owning ID or edition; issuer or scope mismatch must not silently coalesce or resolve.
