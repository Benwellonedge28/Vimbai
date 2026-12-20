<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `authorised_query_projection.rs`, `causation_query.rs`, `checkpoint_query.rs`, `consumer_query.rs`, `correlation_query.rs`, `delivery_query.rs`, `event_lookup.rs`, `event_type_query.rs`, `historical_query.rs`, `pagination_binding.rs`, `partition_query.rs`, `producer_query.rs`, `stream_query.rs`, `subscription_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2313.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Expose only declared child interfaces: `authorised_query_projection.rs`, `causation_query.rs`, `checkpoint_query.rs`, `consumer_query.rs`, `correlation_query.rs`, `delivery_query.rs`, `event_lookup.rs`, `event_type_query.rs`, `historical_query.rs`, `pagination_binding.rs`, `partition_query.rs`, `producer_query.rs`, `stream_query.rs`, `subscription_query.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `authorised_query_projection.rs`, `causation_query.rs`, `checkpoint_query.rs`, `consumer_query.rs`, `correlation_query.rs`, `delivery_query.rs`, `event_lookup.rs`, `event_type_query.rs`, `historical_query.rs`, `pagination_binding.rs`, `partition_query.rs`, `producer_query.rs`, `stream_query.rs`, `subscription_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
current scope and approved declarative filters
   ↓
Src Queries module boundary
   ↓
authorized projection and access review
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A once-authorized subscription is revoked while buffered. The next read reveals no protected payload or existence. An unrecognized filter returns typed failure rather than broadening the audience. In a synthetic composition fixture, import each previously qualified child (`authorised_query_projection.rs`, `causation_query.rs`, `checkpoint_query.rs`, `consumer_query.rs`, `correlation_query.rs`, `delivery_query.rs`, `event_lookup.rs`, `event_type_query.rs`, `historical_query.rs`, `pagination_binding.rs`, `partition_query.rs`, `producer_query.rs`, `stream_query.rs`, `subscription_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
