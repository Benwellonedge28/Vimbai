<!-- Invalidation / policy trigger; planned design only, no implementation claimed. -->

# Ownership

This file owns the policy trigger contract for Cache `invalidation/triggers`. The planned target `src/invalidation/triggers/policy_trigger.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1129.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For policy trigger, link the invalidation / triggers record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Invalidation / policy trigger
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible policy trigger work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/invalidation/triggers/policy_trigger.rs, use an isolated fixture for this contract: For policy trigger, link the invalidation / triggers record to its original source edition, scope and cutoff. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
