<!-- Query cache / query scope binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the query scope binding contract for Cache `query_cache`. The planned target `src/query_cache/query_scope_binding.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1502.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For query scope binding, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Query cache / query scope binding
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible query scope binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/query_cache/query_scope_binding.rs, use an isolated fixture for this contract: For query scope binding, require current scoped policy and audience references. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
