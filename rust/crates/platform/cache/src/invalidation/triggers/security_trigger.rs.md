<!-- Security Trigger; planned design only, no implementation claimed. -->

# Ownership

This file owns the security trigger contract for Cache `invalidation/triggers`. The pinned owner design declares `src/invalidation/triggers/security_trigger.rs` at line 1130.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For security trigger, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Security Trigger
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible security trigger work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Invalidate generation 7 during refill. A delayed generation-7 payload cannot repopulate generation 8 even if its TTL has not elapsed. At this module boundary, assert: Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For security trigger, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use.
