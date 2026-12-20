<!-- Scoped Subscription Index; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped subscription index contract for Events `isolation`. The pinned owner design declares `src/isolation/scoped_subscription_index.rs` at line 1926.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Carry scoped subscription index with the exact qualified isolation record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
current scope and approved declarative filters
   ↓
Scoped Subscription Index
   ↓
authorized projection and access review
~~~

# Scalability

No semantic limit is imposed on eligible scoped subscription index work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A once-authorized subscription is revoked while buffered. The next read reveals no protected payload or existence. An unrecognized filter returns typed failure rather than broadening the audience. At this module boundary, assert: Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Carry scoped subscription index with the exact qualified isolation record. Do not infer another scope, source revision or owner outcome.
