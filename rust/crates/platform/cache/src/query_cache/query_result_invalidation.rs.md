<!-- Query cache / query result invalidation; planned design only, no implementation claimed. -->

# Ownership

This file owns the query result invalidation contract for Cache `query_cache`. The planned target `src/query_cache/query_result_invalidation.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1508.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For query result invalidation, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Query cache / query result invalidation
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible query result invalidation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/query_cache/query_result_invalidation.rs, use an isolated fixture for this contract: For query result invalidation, preserve raw source reference and declared units or code namespace. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
