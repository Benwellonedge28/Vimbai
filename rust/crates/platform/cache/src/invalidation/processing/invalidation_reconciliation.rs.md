<!-- Invalidation / invalidation reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the invalidation reconciliation contract for Cache `invalidation/processing`. The planned target `src/invalidation/processing/invalidation_reconciliation.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1140.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For invalidation reconciliation, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Invalidation / invalidation reconciliation
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible invalidation reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/invalidation/processing/invalidation_reconciliation.rs, use an isolated fixture for this contract: For invalidation reconciliation, preserve raw source reference and declared units or code namespace. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
