**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI CACHE

### Comprehensive platform architecture and engineering design specification

| Specification          | Definition                                                                         |
| ---------------------- | ---------------------------------------------------------------------------------- |
| Target directory       | rust/crates/platform/cache/                                                        |
| Design document        | CACHE-DESIGN.md                                                                    |
| Architectural layer    | Platform                                                                           |
| Target readiness       | D4 — implementation readiness                                                      |
| Language               | Safe Rust                                                                          |
| Architecture           | Offline-first, distributed, federated and sovereign                                |
| Primary responsibility | Cache management, data reuse, freshness, invalidation and performance acceleration |
| Financial authority    | Ledger Core                                                                        |
| Deployment scope       | Resource-constrained offline devices to globally distributed organisations         |

### PART I — ACTUAL REPOSITORY INSPECTION

### 1\. Verified repository structure

I accessed the actual Vimbai repository through the Repository Manager.

Verified commit: `79d03fb342158e32e6416d8192b3b923ea63e9a2`

[View the verified Cache crate on GitHub](https://github.com/Benwellonedge28/Vimbai/tree/79d03fb342158e32e6416d8192b3b923ea63e9a2/rust/crates/platform/cache)

The existing directory structure is:

```text
rust/crates/platform/cache/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── cache.rs
```

| Existing file | Size         |
| ------------- | ------------ |
| Cargo.toml    | 356 bytes    |
| src/lib.rs    | 380 bytes    |
| src/cache.rs  | 15,279 bytes |
| Total         | 16,015 bytes |

The existing Cache crate shall be expanded and strengthened rather than replaced with a separate Cache V2 implementation.

The fundamental architectural rule is that Vimbai must remain financially correct even when every cache is empty, unavailable, expired or destroyed.

### 2\. Verified package manifest

The actual `Cargo.toml` contains:

```toml
[package]
name = "vimbai_cache"
version = "0.3.0"
edition = "2021"
description = "Cache service: keyed entries with a life, a size limit, and the counts a cache keeps of itself."
license = "Proprietary"

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { package = "vimbai_store", path = "../../adapters/database" }
serde_json = "1"
```

The package name `vimbai_cache` shall be preserved.

Both existing Rust source files enforce:

```rust
#![forbid(unsafe_code)]
```

### 3\. Existing architectural behaviour

The documentation in `lib.rs` explicitly states that the original cache stored entries in process memory, whereas the current implementation stores them in the shared database so replicas can access the same cache.

The current implementation therefore provides a database-backed, Book-scoped cache, rather than a complete multi-tier caching infrastructure.

Shared database storage alone does not establish distributed cache consistency or atomic concurrent operations.

### 4\. Existing persistent records

```rust
pub const ENTRY: RecordKind =
    RecordKind::new(
        "CacheEntry",
        "OWNS_CACHE_ENTRY"
    );

pub const COUNTS: RecordKind =
    RecordKind::new(
        "CacheCounter",
        "OWNS_CACHE_COUNTER"
    );
```

Existing cache entry fields include:

| Field      | Purpose                      |
| ---------- | ---------------------------- |
| id         | Persistent record identity   |
| key        | Cache lookup key             |
| value      | JSON-encoded cached value    |
| expires_at | Expiration timestamp         |
| created_at | Creation timestamp           |
| touched_at | Most recent access timestamp |

Existing counters include hits, misses, evictions and sets.

### 5\. Existing public operations

| Function       | Existing responsibility             |
| -------------- | ----------------------------------- |
| read()         | Retrieve a non-expired cached value |
| write()        | Create or replace a cached value    |
| remove()       | Remove a cached entry               |
| clear()        | Clear the Book-scoped cache         |
| cache_totals() | Retrieve cache statistics           |

Existing internal functions:

```text
counts()
count_up()
entries()
answer()
remaining()
oldest_touched()
```

### 6\. Existing fixed limits

```rust
pub const MAX_SIZE: u32 = 10_000;
pub const DEFAULT_TTL: i64 = 3_600;
```

The implementation also contains:

```rust
Records::new(graph, ENTRY).list(scope, 100_000)
```

And:

```rust
Records::new(graph, COUNTS).list(scope, 10)
```

| Setting                     | Current value       |
| --------------------------- | ------------------- |
| Default entry capacity      | 10,000 entries      |
| Default time to live        | 3,600 seconds       |
| Entry retrieval limit       | 100,000 records     |
| Counter retrieval limit     | 10 records          |
| Eviction strategy           | Least recently used |
| Cached value representation | JSON                |

These defaults must become configurable policies. Fixed retrieval limits must not determine correctness.

### 7\. Existing strengths

The implementation already provides useful foundations:

* Book-scoped storage.

* Time-based expiration.

* Least-recently-used eviction.

* Replacement of existing keys.

* Explicit hit and miss responses.

* Removal and clearing operations.

* Cache performance counters.

* Deterministic clock injection through request parameters.

* Shared persistent storage.

* Safe Rust enforcement.

These behaviours should be preserved where appropriate, with stronger contracts and concurrency guarantees.

### 8\. Verified implementation weaknesses

| Existing implementation                          | Required improvement                          |
| ------------------------------------------------ | --------------------------------------------- |
| Every lookup retrieves up to 100,000 entries     | Indexed direct-key lookup                     |
| Every hit updates persistent storage             | Low-overhead access tracking                  |
| Every hit or miss updates persistent counters    | Concurrent, aggregated metrics                |
| Eviction sorts all retrieved entries             | Efficient eviction indexes                    |
| Capacity measured only by entry count            | Byte-weighted resource accounting             |
| Caller controls max_size                         | Authorised capacity policies                  |
| Caller supplies now                              | Trusted clock binding                         |
| Invalid TTL silently becomes default TTL         | Explicit validation                           |
| Unchecked now + ttl arithmetic                   | Checked temporal arithmetic                   |
| Unchecked expiration subtraction                 | Overflow-safe expiration evaluation           |
| Counter updates use read-modify-write            | Atomic or safely aggregated counters          |
| Counter lookup selects first record              | Canonical counter identity                    |
| Key uniqueness not explicitly enforced           | Scoped unique-key guarantees                  |
| Eviction and insertion are separate operations   | Atomic or recoverable admission               |
| Expired-entry deletion can race with replacement | Conditional generation-aware deletion         |
| Clear operation deletes entries sequentially     | Scoped generation invalidation                |
| Clear operation has a fixed retrieval boundary   | Complete logical invalidation                 |
| Arbitrary JSON values accepted                   | Typed cache namespaces and schemas            |
| Missing value becomes JSON null                  | Distinguish absent, null and negative entries |
| No source revision information                   | Version-aware freshness                       |
| No dependency tracking                           | Dependency-based invalidation                 |
| No invalidation events                           | Event-driven coherence                        |
| No cache stampede prevention                     | Single-flight loading                         |
| No explicit in-memory cache tier                 | Multi-tier caching                            |
| No entry byte-size limit                         | Resource-aware admission                      |
| No stale-write protection                        | Generation and revision guards                |
| No explicit corruption detection                 | Integrity verification                        |
| No provider abstraction                          | Pluggable cache backends                      |
| No offline freshness classification              | Explicit offline cache semantics              |
| No cache-specific sensitivity policies           | Confidentiality-aware caching                 |

The current implementation is a functional basic cache service. It is not yet a production-grade universal caching platform.

### 9\. Existing test coverage

Five unit tests exist in `src/cache.rs`.

| Test                                               | Verified behaviour                           |
| -------------------------------------------------- | -------------------------------------------- |
| a_value_is_held_for_its_life_and_then_it_is_gone   | TTL expiration and hit/miss counting         |
| a_read_marks_an_entry_as_the_most_recently_used    | LRU eviction                                 |
| writing_the_same_key_again_replaces_what_was_there | Replacement and default TTL                  |
| removing_and_clearing_say_what_went                | Removal, clearing and missing-key validation |
| the_counts_are_the_caches_own                      | Cache counters and hit-rate calculation      |

These tests use `vimbai_store::fake::MemoryGraph`.

They establish basic functional behaviour but do not demonstrate production database concurrency, distributed coherence, crash recovery, security isolation or large-scale performance.

### PART II — ARCHITECTURAL PURPOSE

### 10\. What Vimbai Cache should become

Vimbai Cache shall become a universal, adaptive, resource-efficient acceleration layer for the entire Vimbai ecosystem.

It should accelerate:

* Financial statements and reports.

* Accounting projections.

* Repeated database queries.

* Dashboard data.

* Reference information.

* Frequently accessed Book metadata.

* Currency and exchange-rate observations.

* Configuration and policy retrieval.

* Document metadata and derived previews.

* Calculation results.

* Application and API responses.

* Offline access to permitted derived information.

* Distributed workloads.

The cache must never become the authoritative owner of the underlying information.

### 11\. Cache versus authoritative storage

Vimbai applications and services

Request information

### Vimbai Cache

Validate scope, freshness, version and availability

Valid cache hit

Return reusable information

Cache miss or invalid entry

Retrieve from authoritative owner

Authoritative services

Ledger Core · Accounting · Database · Identity · Other domains

A cache hit must never bypass authorisation, financial invariants or applicable freshness requirements.

### 12\. Cross-crate ownership

| Component       | Authoritative responsibility                            |
| --------------- | ------------------------------------------------------- |
| Cache           | Reuse, admission, expiration, invalidation and eviction |
| Ledger Core     | Financial commitments and authoritative ledger state    |
| Ledger Services | Ledger operations and service interfaces                |
| Accounting      | Accounting recognition and financial statements         |
| Calculations    | Reusable mathematical and financial algorithms          |
| Database        | Durable storage, indexes and transactions               |
| Events          | Event publication, distribution and replay              |
| Runtime         | Resource allocation, workers and scheduling             |
| Offline Sync    | Authoritative data replication and reconciliation       |
| Security        | Security policy and enforcement                         |
| Identity        | Authentication and identity                             |
| RBAC            | Role-based authorisation                                |
| ABAC            | Attribute-based authorisation                           |
| Tenancy         | Tenant and organisation boundaries                      |
| Documents       | Document ownership and storage                          |
| Intelligence    | Reasoning and recommendations                           |
| Audit           | Independent assurance                                   |
| Common          | Shared primitives                                       |

These are target ownership boundaries; exact dependency interfaces must be reconciled against the neighbouring crates before implementation.

### 13\. Non-responsibilities

Cache must not implement another ledger, database, accounting engine, distributed consensus system, synchronisation protocol, security engine, calculation engine or authoritative document repository.

In particular:

A cache is not a backup. A cache is not a ledger. A cache is not an authoritative offline database.

Destroying the cache must not destroy committed financial transactions or irreplaceable business information.

### PART III — PROPOSED ROOT ARCHITECTURE

### 14\. Expanded crate structure

```text
rust/crates/platform/cache/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── CACHE-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── policies/
├── profiles/
├── fixtures/
├── docs/
│
├── src/
├── tests/
├── benches/
└── examples/
```

All additional directories and files specified below are proposed expansions, not claims that they currently exist.

The repository's Platform directory was also inspected at the same commit. Existing neighbouring crates include `access-control`, `admin`, `alerts`, `books`, `documents`, `events`, `identity`, `integrations`, `intelligence`, `monetization`, `notifications` and `offline-sync`.

Cache must cooperate with these existing components rather than introduce competing implementations.

### PART IV — FOUNDATION

### 15\. Canonical cache foundations

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── cache_identity.rs
│   ├── entry_identity.rs
│   ├── namespace_identity.rs
│   ├── partition_identity.rs
│   ├── generation.rs
│   ├── revision.rs
│   ├── scope.rs
│   ├── provenance.rs
│   ├── time.rs
│   ├── weight.rs
│   └── invariants.rs
│
├── model/
│   ├── mod.rs
│   ├── cache_entry.rs
│   ├── cache_key.rs
│   ├── cache_value.rs
│   ├── cache_metadata.rs
│   ├── cache_namespace.rs
│   ├── cache_policy.rs
│   ├── cache_context.rs
│   ├── cache_capacity.rs
│   ├── cache_dependency.rs
│   ├── cache_freshness.rs
│   ├── cache_receipt.rs
│   └── cache_outcome.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── cache_backend.rs
    ├── cache_repository.rs
    ├── authoritative_loader.rs
    ├── invalidation_provider.rs
    ├── clock_provider.rs
    ├── resource_provider.rs
    ├── authorisation_provider.rs
    └── operation_outcome.rs
```

Common shall remain authoritative for reusable identifiers, temporal primitives, monetary types and shared error contracts.

Cache-specific types shall exist only where they represent genuine caching semantics.

### PART V — CACHE ENGINE

### 16\. Core cache orchestration

```text
src/engine/
├── mod.rs
├── cache_engine.rs
├── engine_context.rs
├── engine_configuration.rs
├── engine_builder.rs
├── engine_capabilities.rs
├── engine_lifecycle.rs
│
├── operations/
│   ├── mod.rs
│   ├── get.rs
│   ├── get_many.rs
│   ├── put.rs
│   ├── put_many.rs
│   ├── get_or_load.rs
│   ├── replace.rs
│   ├── compare_and_replace.rs
│   ├── contains.rs
│   ├── touch.rs
│   ├── remove.rs
│   ├── remove_many.rs
│   ├── invalidate.rs
│   ├── clear.rs
│   └── operation_receipt.rs
│
└── processing/
    ├── mod.rs
    ├── request_validation.rs
    ├── policy_resolution.rs
    ├── backend_selection.rs
    ├── operation_execution.rs
    └── outcome_resolution.rs
```

The engine shall coordinate cache operations without embedding business-specific accounting, payroll, taxation or other domain calculations.

### 17\. Explicit cache outcomes

| Outcome      | Meaning                                                  |
| ------------ | -------------------------------------------------------- |
| Hit          | Valid reusable entry exists                              |
| Miss         | No applicable entry exists                               |
| Expired      | Entry exceeded its permitted lifetime                    |
| Invalidated  | Entry no longer represents an acceptable source revision |
| Stale        | Entry is older than the requested freshness requirement  |
| Negative hit | Authoritative absence was previously established         |
| Unavailable  | Cache backend cannot currently be accessed               |
| Corrupted    | Entry failed integrity validation                        |
| Rejected     | Entry or operation violates applicable policy            |
| Bypassed     | Cache intentionally not used                             |

A cache miss must never be interpreted as proof that the authoritative record does not exist.

### PART VI — CACHE REGISTRY

### 18\. Extensible cache registration

```text
src/registry/
├── mod.rs
├── cache_registry.rs
├── cache_descriptor.rs
├── namespace_registry.rs
├── backend_registry.rs
├── policy_registry.rs
├── strategy_registry.rs
│
├── registration/
│   ├── mod.rs
│   ├── cache_registration.rs
│   ├── namespace_registration.rs
│   ├── backend_registration.rs
│   ├── strategy_registration.rs
│   └── registration_validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── deactivation.rs
    ├── deprecation.rs
    ├── retirement.rs
    └── compatibility.rs
```

Adding a new Vimbai crate or Book type must not require rewriting the cache engine.

Authoritative components should register cache namespaces, value contracts, freshness requirements, invalidation dependencies and applicable resource policies.

### PART VII — NAMESPACES

### 19\. Independent cache namespaces

```text
src/namespaces/
├── mod.rs
├── namespace.rs
├── namespace_descriptor.rs
├── namespace_context.rs
├── namespace_policy.rs
├── namespace_owner.rs
├── namespace_generation.rs
├── namespace_isolation.rs
├── namespace_capacity.rs
├── namespace_invalidation.rs
└── namespace_lifecycle.rs
```

Illustrative namespaces:

```text
accounting.statements
accounting.projections
ledger.read_models
books.metadata
documents.previews
calculations.results
currency.observations
configuration.resolved
notifications.inbox_views
inventory.availability_views
```

These are examples of registration names, not fixed namespaces embedded permanently in the engine.

Each namespace shall have an authoritative owner.

### PART VIII — CACHE KEYS

### 20\. Canonical key architecture

```text
src/keys/
├── mod.rs
├── cache_key.rs
├── key_descriptor.rs
├── key_builder.rs
├── key_schema.rs
│
├── components/
│   ├── mod.rs
│   ├── namespace_component.rs
│   ├── scope_component.rs
│   ├── resource_component.rs
│   ├── parameter_component.rs
│   ├── revision_component.rs
│   ├── representation_component.rs
│   └── visibility_component.rs
│
└── processing/
    ├── mod.rs
    ├── canonicalisation.rs
    ├── parameter_normalisation.rs
    ├── fingerprint_binding.rs
    ├── collision_guard.rs
    ├── key_validation.rs
    └── key_versioning.rs
```

A financial statement cache key may depend on:

* Tenant and Book.

* Statement type.

* Reporting period.

* Ledger snapshot.

* Accounting policy revision.

* Reporting currency.

* Consolidation scope.

* Authorised visibility context.

* Representation version.

Two requests must not share a cache entry merely because they use the same textual key.

Canonical key construction must prevent accidental collisions and cross-tenant disclosure.

### PART IX — CACHE VALUES

### 21\. Typed cached information

```text
src/values/
├── mod.rs
├── cache_value.rs
├── value_descriptor.rs
├── value_schema.rs
├── value_version.rs
│
├── representations/
│   ├── mod.rs
│   ├── structured_value.rs
│   ├── binary_value.rs
│   ├── scalar_value.rs
│   ├── collection_value.rs
│   ├── reference_value.rs
│   ├── null_value.rs
│   └── negative_value.rs
│
├── encoding/
│   ├── mod.rs
│   ├── serialization_binding.rs
│   ├── deserialization_binding.rs
│   ├── canonical_encoding.rs
│   ├── schema_validation.rs
│   └── compatibility.rs
│
└── protection/
    ├── mod.rs
    ├── integrity_binding.rs
    ├── size_validation.rs
    ├── sensitivity_binding.rs
    └── corruption_detection.rs
```

The existing arbitrary JSON interface may remain temporarily as a compatibility interface.

Production namespaces should declare their expected value types, schema versions and serialization contracts.

A missing entry, a legitimate null value and an authoritative negative result must remain distinguishable.

### PART X — MULTI-TIER CACHING

### 22\. Hierarchical cache architecture

```text
src/tiers/
├── mod.rs
├── cache_tier.rs
├── tier_descriptor.rs
├── tier_registry.rs
├── tier_policy.rs
│
├── request_local/
│   ├── mod.rs
│   ├── request_cache.rs
│   ├── request_scope.rs
│   └── request_lifecycle.rs
│
├── process_local/
│   ├── mod.rs
│   ├── memory_cache.rs
│   ├── memory_index.rs
│   ├── memory_budget.rs
│   └── memory_lifecycle.rs
│
├── persistent_local/
│   ├── mod.rs
│   ├── persistent_cache.rs
│   ├── storage_binding.rs
│   ├── persistence_policy.rs
│   └── recovery_binding.rs
│
├── shared/
│   ├── mod.rs
│   ├── shared_cache.rs
│   ├── shared_backend_binding.rs
│   └── shared_coherence.rs
│
└── hierarchy/
    ├── mod.rs
    ├── tier_selection.rs
    ├── tier_lookup.rs
    ├── tier_promotion.rs
    ├── tier_demotion.rs
    ├── tier_invalidation.rs
    └── hierarchy_verification.rs
```

Application request

L0 — Request-local cache

Reuse within one operation

L1 — Process memory

Fast local access

L2 — Persistent local cache

Reusable across application restarts

L3 — Shared distributed cache

Reusable across authorised replicas

Authoritative source

Ledger, database or owning domain

Illustrative lookup hierarchy. Deployment profiles may omit unnecessary tiers.

Not every installation requires every tier.

An offline mobile device may use request-local, memory and persistent-local caching. An enterprise deployment may additionally use shared cache infrastructure.

### PART XI — CACHE BACKENDS

### 23\. Pluggable backend contracts

```text
src/backends/
├── mod.rs
├── backend.rs
├── backend_descriptor.rs
├── backend_capability.rs
├── backend_registry.rs
│
├── memory/
│   ├── mod.rs
│   ├── memory_backend.rs
│   ├── concurrent_index.rs
│   ├── entry_storage.rs
│   └── memory_accounting.rs
│
├── store/
│   ├── mod.rs
│   ├── graph_store_backend.rs
│   ├── indexed_lookup_binding.rs
│   ├── transaction_binding.rs
│   ├── conditional_update_binding.rs
│   └── store_backend_verification.rs
│
├── external/
│   ├── mod.rs
│   ├── external_backend_contract.rs
│   ├── shared_backend_binding.rs
│   ├── capability_mapping.rs
│   └── backend_receipt_mapping.rs
│
└── testing/
    ├── mod.rs
    ├── deterministic_backend.rs
    ├── failure_backend.rs
    └── simulated_backend.rs
```

The current Graph-based cache shall become the initial persistent backend.

SQLite, PostgreSQL and external storage engines must remain behind appropriate database or integration adapters.

Optional external cache systems may be supported through adapters, but Vimbai must not depend on a mandatory external cache server.

### PART XII — CACHING STRATEGIES

### 24\. Configurable caching patterns

```text
src/strategies/
├── mod.rs
├── strategy.rs
├── strategy_descriptor.rs
├── strategy_selection.rs
├── cache_aside.rs
├── read_through.rs
├── write_through_binding.rs
├── write_around.rs
├── refresh_ahead.rs
├── stale_while_revalidate.rs
├── stale_if_error.rs
├── negative_caching.rs
├── immutable_caching.rs
├── snapshot_caching.rs
├── bypass.rs
└── strategy_verification.rs
```

| Strategy               | Intended use                                                   |
| ---------------------- | -------------------------------------------------------------- |
| Cache-aside            | Application loads authoritative information on miss            |
| Read-through           | Registered loader retrieves authoritative information          |
| Write-through binding  | Refresh cache after authoritative commitment                   |
| Write-around           | Commit authoritative changes and invalidate affected entries   |
| Refresh-ahead          | Refresh frequently accessed entries before expiration          |
| Stale-while-revalidate | Temporarily reuse explicitly permitted stale information       |
| Stale-if-error         | Display permitted historical information during source failure |
| Negative caching       | Temporarily reuse authoritative absence                        |
| Immutable caching      | Reuse immutable version-addressed information                  |
| Snapshot caching       | Reuse information associated with a particular snapshot        |
| Bypass                 | Retrieve directly from the authoritative owner                 |

Authoritative financial writes must never be acknowledged merely because they entered a write-back cache.

Cache shall not implement deferred financial commitment.

### PART XIII — CACHE ADMISSION

### 25\. Decide what should be cached

```text
src/admission/
├── mod.rs
├── admission_policy.rs
├── admission_context.rs
├── admission_candidate.rs
├── admission_decision.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── value_size.rs
│   ├── access_frequency.rs
│   ├── computation_cost.rs
│   ├── retrieval_cost.rs
│   ├── reuse_probability.rs
│   ├── sensitivity.rs
│   └── resource_availability.rs
│
└── processing/
    ├── mod.rs
    ├── admission_validation.rs
    ├── admission_reservation.rs
    ├── admission_commitment.rs
    ├── admission_rejection.rs
    └── admission_receipt.rs
```

Not every value should enter the cache.

An enormous, rarely reused report may consume more resources than recomputing it when needed. A frequently accessed small reference table may be highly beneficial.

Admission policies must consider memory, storage, energy, retrieval cost, privacy and expected reuse.

### PART XIV — CAPACITY MANAGEMENT

### 26\. Resource-weighted cache capacity

```text
src/capacity/
├── mod.rs
├── capacity_policy.rs
├── capacity_budget.rs
├── capacity_snapshot.rs
├── entry_count_budget.rs
├── memory_byte_budget.rs
├── storage_byte_budget.rs
├── metadata_budget.rs
├── namespace_budget.rs
├── tenant_budget.rs
├── book_budget.rs
├── capacity_reservation.rs
├── capacity_release.rs
├── capacity_reconciliation.rs
└── capacity_verification.rs
```

The existing `MAX_SIZE = 10_000` must not remain the universal capacity.

Capacity should be based on actual resource budgets.

### Illustrative cache capacity calculator

Estimated capacity, not measured Vimbai performance

Memory budget

64 MiB

Average entry size16 KiB

Reserved overhead

20%

Estimated usable entry capacity

### 3,276

Entry storage: 51.2 MiBOverhead: 12.8 MiB

Actual accounting must include keys, values, indexes, allocation overhead, metadata and concurrent reservations.

### PART XV — EVICTION

### 27\. Expansion of existing LRU eviction

```text
src/eviction/
├── mod.rs
├── eviction_policy.rs
├── eviction_candidate.rs
├── eviction_context.rs
├── eviction_reason.rs
│
├── strategies/
│   ├── mod.rs
│   ├── least_recently_used.rs
│   ├── least_frequently_used.rs
│   ├── first_in_first_out.rs
│   ├── expiration_first.rs
│   ├── weighted_eviction.rs
│   ├── cost_aware_eviction.rs
│   ├── segmented_lru.rs
│   ├── frequency_admission.rs
│   └── adaptive_eviction.rs
│
├── indexes/
│   ├── mod.rs
│   ├── recency_index.rs
│   ├── frequency_index.rs
│   ├── expiration_index.rs
│   └── weight_index.rs
│
└── execution/
    ├── mod.rs
    ├── candidate_selection.rs
    ├── eviction_reservation.rs
    ├── conditional_eviction.rs
    ├── eviction_execution.rs
    └── eviction_receipt.rs
```

The existing LRU behaviour shall remain available.

However, selecting an eviction candidate should not require loading and sorting the entire cache.

Eviction must also account for expired entries, resource weight, tenant fairness and concurrent replacement.

### 28\. Eviction strategy comparison

| Strategy            | Suitable workload                                 |
| ------------------- | ------------------------------------------------- |
| LRU                 | Recently reused information                       |
| LFU                 | Frequently reused reference information           |
| FIFO                | Simple predictable workloads                      |
| Expiration-first    | Short-lived information                           |
| Weighted eviction   | Entries with significantly different sizes        |
| Cost-aware eviction | Expensive-to-recompute results                    |
| Segmented LRU       | Mixed temporary and frequently reused information |
| Adaptive eviction   | Workloads that change over time                   |

No single eviction strategy is optimal for every Vimbai deployment.

### PART XVI — EXPIRATION

### 29\. Time-based lifecycle management

```text
src/expiration/
├── mod.rs
├── expiration_policy.rs
├── expiration_context.rs
├── expiration_time.rs
├── expiration_index.rs
│
├── lifetimes/
│   ├── mod.rs
│   ├── absolute_expiration.rs
│   ├── sliding_expiration.rs
│   ├── idle_expiration.rs
│   ├── fixed_lifetime.rs
│   └── version_bound_lifetime.rs
│
└── processing/
    ├── mod.rs
    ├── expiration_evaluation.rs
    ├── lazy_expiration.rs
    ├── scheduled_expiration.rs
    ├── conditional_removal.rs
    ├── expired_entry_cleanup.rs
    └── expiration_receipt.rs
```

The current one-hour TTL shall become a compatibility default, not a universal requirement.

Different information requires different lifetimes.

For example, immutable historical document previews may remain reusable for long periods, whereas a current financial balance may become obsolete immediately after a transaction commits.

### PART XVII — TEMPORAL CORRECTNESS

### 30\. Trusted clock architecture

```text
src/time/
├── mod.rs
├── clock_binding.rs
├── monotonic_time_binding.rs
├── wall_clock_binding.rs
├── timestamp_validation.rs
├── duration_validation.rs
├── checked_arithmetic.rs
├── clock_skew.rs
├── clock_rollback.rs
├── restart_time_reconciliation.rs
└── temporal_verification.rs
```

The existing injected clock is useful for deterministic testing.

Production requests, however, must not be able to extend cache lifetimes by supplying arbitrary timestamps.

Monotonic time should govern elapsed durations where available. Persistent and distributed expiration must account for trusted wall-clock information, clock uncertainty and restart behaviour.

All temporal arithmetic must be checked for overflow.

### PART XVIII — FRESHNESS

### 31\. Source-aware freshness management

```text
src/freshness/
├── mod.rs
├── freshness_requirement.rs
├── freshness_policy.rs
├── freshness_context.rs
├── freshness_state.rs
│
├── evidence/
│   ├── mod.rs
│   ├── source_revision.rs
│   ├── source_snapshot.rs
│   ├── source_watermark.rs
│   ├── observation_time.rs
│   ├── validation_time.rs
│   └── freshness_evidence.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── time_based_freshness.rs
│   ├── revision_based_freshness.rs
│   ├── snapshot_based_freshness.rs
│   ├── dependency_freshness.rs
│   ├── bounded_staleness.rs
│   └── freshness_resolution.rs
│
└── outcomes/
    ├── mod.rs
    ├── fresh.rs
    ├── stale.rs
    ├── expired.rs
    ├── unknown.rs
    └── freshness_receipt.rs
```

### 32\. TTL is not proof of correctness

Consider a cached account balance:

10:00 — Authoritative balance cached

### $1,000

10:01 — New transaction commits

Additional receipt

+$250

Old cached balance

### $1,000

TTL has not expired, but source revision changed.

Authoritative balance

### $1,250

New committed ledger snapshot.

A cache entry may still have 59 minutes remaining and nevertheless be financially outdated.

Therefore, financial freshness must depend on authoritative revisions and snapshots, not TTL alone.

### PART XIX — INVALIDATION

### 33\. Comprehensive invalidation infrastructure

```text
src/invalidation/
├── mod.rs
├── invalidation_request.rs
├── invalidation_identity.rs
├── invalidation_context.rs
├── invalidation_policy.rs
│
├── scopes/
│   ├── mod.rs
│   ├── key_invalidation.rs
│   ├── namespace_invalidation.rs
│   ├── tag_invalidation.rs
│   ├── dependency_invalidation.rs
│   ├── book_invalidation.rs
│   ├── tenant_invalidation.rs
│   └── installation_invalidation.rs
│
├── triggers/
│   ├── mod.rs
│   ├── event_trigger.rs
│   ├── revision_trigger.rs
│   ├── policy_trigger.rs
│   ├── security_trigger.rs
│   ├── schema_trigger.rs
│   └── manual_trigger.rs
│
└── processing/
    ├── mod.rs
    ├── invalidation_validation.rs
    ├── generation_increment.rs
    ├── invalidation_propagation.rs
    ├── invalidation_checkpoint.rs
    ├── invalidation_reconciliation.rs
    └── invalidation_receipt.rs
```

Invalidation must be a first-class capability rather than relying entirely on expiration.

### PART XX — GENERATION-BASED INVALIDATION

### 34\. Efficient logical clearing

```text
src/generations/
├── mod.rs
├── generation_identity.rs
├── generation_registry.rs
├── namespace_generation.rs
├── scope_generation.rs
├── generation_transition.rs
├── generation_validation.rs
├── obsolete_generation.rs
├── generation_cleanup.rs
└── generation_verification.rs
```

The current `clear()` operation retrieves records and deletes them individually.

A stronger design shall support logical invalidation by changing the applicable generation.

Before clearing

Generation 7

Existing entries are eligible

Authorised generation increment

After clearing

Generation 8

Generation 7 entries are no longer eligible

Physical cleanup may occur later without making obsolete entries visible.

Generation invalidation must itself be authoritative and consistently observed by applicable cache tiers.

Logical clearing does not substitute for physical deletion when privacy or security requires actual data removal.

### PART XXI — DEPENDENCY TRACKING

### 35\. Source dependency management

```text
src/dependencies/
├── mod.rs
├── cache_dependency.rs
├── dependency_identity.rs
├── dependency_set.rs
├── dependency_index.rs
├── source_reference.rs
├── source_revision_binding.rs
├── reverse_dependency_index.rs
├── dependency_registration.rs
├── dependency_resolution.rs
├── dependency_invalidation.rs
├── dependency_cycle_guard.rs
└── dependency_verification.rs
```

A cached financial statement may depend on multiple authoritative sources.

For example:

```text
Financial statement
├── Ledger snapshot
├── Accounting policy revision
├── Reporting currency
├── Exchange-rate observations
├── Organisation structure
├── Consolidation scope
└── Reporting parameters
```

The authoritative accounting service declares these dependencies. Cache tracks them and invalidates reusable results when required.

Cache does not determine accounting recognition or consolidation rules.

### PART XXII — TAGGING

### 36\. Logical entry grouping

```text
src/tags/
├── mod.rs
├── cache_tag.rs
├── tag_namespace.rs
├── tag_registry.rs
├── tag_index.rs
├── tag_assignment.rs
├── tag_removal.rs
├── tag_query.rs
├── tag_invalidation.rs
└── tag_verification.rs
```

Tags allow related cache entries to be invalidated together without relying on unsafe textual key-prefix matching.

Tag ownership and scope must be validated.

### PART XXIII — CACHE COHERENCE

### 37\. Multi-tier consistency

```text
src/coherence/
├── mod.rs
├── coherence_policy.rs
├── coherence_context.rs
├── coherence_state.rs
│
├── models/
│   ├── mod.rs
│   ├── revision_validated.rs
│   ├── snapshot_consistent.rs
│   ├── bounded_staleness.rs
│   ├── eventual_coherence.rs
│   └── immutable_coherence.rs
│
├── processing/
│   ├── mod.rs
│   ├── generation_validation.rs
│   ├── revision_validation.rs
│   ├── tier_reconciliation.rs
│   ├── invalidation_ordering.rs
│   ├── missed_invalidation.rs
│   └── stale_entry_rejection.rs
│
└── verification/
    ├── mod.rs
    ├── coherence_verification.rs
    ├── partition_verification.rs
    └── coherence_receipt.rs
```

### 38\. Consistency classes

| Class               | Required semantics                                           |
| ------------------- | ------------------------------------------------------------ |
| Immutable           | Reuse exact immutable version                                |
| Snapshot-consistent | Return information from the requested authoritative snapshot |
| Revision-validated  | Verify the applicable source revision                        |
| Bounded staleness   | Permit only explicitly defined age or revision lag           |
| Eventual            | Allow temporary differences for non-critical information     |
| Uncacheable         | Always consult authoritative service                         |

Financial commitment, authentication and security decisions must not rely on eventual cache coherence.

Where strict freshness cannot be established, the operation must bypass the cache, return a clearly identified historical snapshot where permitted, or report unavailability.

### PART XXIV — CACHE LOADING

### 39\. Authoritative source retrieval

```text
src/loading/
├── mod.rs
├── load_request.rs
├── load_context.rs
├── load_policy.rs
├── load_result.rs
│
├── sources/
│   ├── mod.rs
│   ├── authoritative_loader.rs
│   ├── loader_registration.rs
│   ├── loader_capability.rs
│   └── source_selection.rs
│
└── processing/
    ├── mod.rs
    ├── load_authorisation.rs
    ├── load_execution.rs
    ├── source_revision_capture.rs
    ├── dependency_capture.rs
    ├── load_validation.rs
    ├── conditional_publication.rs
    └── load_receipt.rs
```

Cache shall use registered loaders supplied by authoritative components.

It must not directly implement the business logic required to calculate financial statements, tax liabilities, payroll or inventory balances.

### PART XXV — CACHE STAMPEDE PREVENTION

### 40\. Single-flight loading

```text
src/singleflight/
├── mod.rs
├── load_identity.rs
├── load_group.rs
├── load_leader.rs
├── load_waiter.rs
├── load_coalescing.rs
├── load_cancellation.rs
├── load_timeout.rs
├── load_failure.rs
├── leader_recovery.rs
├── distributed_claim_binding.rs
└── singleflight_verification.rs
```

When many requests simultaneously encounter the same cache miss, the cache should avoid unnecessarily repeating the same expensive computation.

Without coalescing

Request 1 → Source

Request 2 → Source

Request 3 → Source

Request 4 → Source

Four independent source operations

With single-flight

Request 1

Request 2

Request 3

Request 4

Shared load

Authoritative source

One compatible source operation

Requests may share a load only when their authorisation, scope, source revision and freshness requirements are compatible.

### PART XXVI — NEGATIVE CACHING

### 41\. Authoritative absence management

```text
src/negative/
├── mod.rs
├── negative_entry.rs
├── negative_reason.rs
├── negative_policy.rs
├── absence_evidence.rs
├── negative_lifetime.rs
├── negative_admission.rs
├── negative_invalidation.rs
└── negative_verification.rs
```

A negative cache entry may represent a resource that an authoritative service confirmed does not exist.

The following must not automatically become negative entries:

* Database failures.

* Network timeouts.

* Permission denials.

* Incomplete synchronisation.

* Uncertain source responses.

* Temporary service unavailability.

A negative entry must be invalidated when the relevant resource is created.

### PART XXVII — REFRESH MANAGEMENT

### 42\. Controlled refresh operations

```text
src/refresh/
├── mod.rs
├── refresh_request.rs
├── refresh_policy.rs
├── refresh_context.rs
├── refresh_candidate.rs
│
├── strategies/
│   ├── mod.rs
│   ├── refresh_on_access.rs
│   ├── refresh_ahead.rs
│   ├── scheduled_refresh.rs
│   ├── event_driven_refresh.rs
│   └── adaptive_refresh.rs
│
└── processing/
    ├── mod.rs
    ├── refresh_eligibility.rs
    ├── refresh_coalescing.rs
    ├── refresh_execution.rs
    ├── refresh_revision_guard.rs
    ├── refresh_failure.rs
    └── refresh_receipt.rs
```

Refresh must not overwrite a newer entry with an older source revision.

Runtime shall provide the general scheduling and worker infrastructure.

### PART XXVIII — PRELOADING AND WARMING

### 43\. Predictive and authorised cache preparation

```text
src/warming/
├── mod.rs
├── warming_request.rs
├── warming_policy.rs
├── warming_plan.rs
├── startup_warming.rs
├── namespace_warming.rs
├── workload_warming.rs
├── scheduled_warming.rs
├── warming_budget.rs
├── warming_checkpoint.rs
├── warming_cancellation.rs
└── warming_receipt.rs

src/prefetch/
├── mod.rs
├── prefetch_request.rs
├── prefetch_policy.rs
├── access_pattern_binding.rs
├── candidate_selection.rs
├── prefetch_budget.rs
├── prefetch_authorisation.rs
├── prefetch_execution.rs
└── prefetch_receipt.rs
```

Cache warming should be optional.

A resource-constrained device must not consume excessive energy, bandwidth or storage preparing information that may never be accessed.

Intelligence may provide access-pattern recommendations, but Cache owns admission and resource decisions.

### PART XXIX — QUERY CACHING

### 44\. Reusable query results

```text
src/query_cache/
├── mod.rs
├── query_descriptor.rs
├── query_fingerprint.rs
├── query_parameter_binding.rs
├── query_scope_binding.rs
├── query_snapshot_binding.rs
├── query_result.rs
├── pagination_context.rs
├── query_dependency_binding.rs
├── query_result_admission.rs
├── query_result_invalidation.rs
└── query_cache_verification.rs
```

Query caching shall preserve:

* Query parameters.

* Authorised visibility.

* Source revision.

* Ordering.

* Pagination semantics.

* Completeness.

* Result schema.

Database remains responsible for query execution, indexes, transaction isolation and query planning.

Cache must not implement another SQL engine.

### PART XXX — CALCULATION CACHING

### 45\. Deterministic result reuse

```text
src/computation/
├── mod.rs
├── computation_descriptor.rs
├── computation_identity.rs
├── input_fingerprint.rs
├── algorithm_version.rs
├── parameter_version.rs
├── deterministic_result.rs
├── result_dependency.rs
├── computation_cost_binding.rs
├── result_admission.rs
├── result_invalidation.rs
└── computation_cache_verification.rs
```

A calculation result should be reusable only when its applicable inputs, algorithm version, parameters and numerical policy remain equivalent.

Calculations remains authoritative for mathematical algorithms.

Cache must not introduce its own interest calculation, depreciation calculation, actuarial model, valuation algorithm or monetary arithmetic implementation.

### PART XXXI — FINANCIAL CACHING

### 46\. Financial information acceleration

```text
src/financial/
├── mod.rs
├── financial_cache_context.rs
├── financial_snapshot_reference.rs
├── financial_freshness_policy.rs
│
├── ledger/
│   ├── mod.rs
│   ├── ledger_snapshot_binding.rs
│   ├── ledger_revision_binding.rs
│   ├── committed_balance_reference.rs
│   ├── transaction_view_binding.rs
│   └── ledger_invalidation_binding.rs
│
├── accounting/
│   ├── mod.rs
│   ├── statement_cache_binding.rs
│   ├── report_cache_binding.rs
│   ├── projection_cache_binding.rs
│   ├── accounting_policy_binding.rs
│   └── reporting_snapshot_binding.rs
│
├── monetary/
│   ├── mod.rs
│   ├── money_encoding_binding.rs
│   ├── currency_binding.rs
│   ├── exchange_rate_reference.rs
│   └── precision_verification.rs
│
└── verification/
    ├── mod.rs
    ├── financial_source_verification.rs
    ├── snapshot_verification.rs
    ├── monetary_integrity.rs
    └── financial_cache_verification.rs
```

These modules provide reusable financial cache contracts and source references. They do not implement financial operations.

Domain-specific cache key construction should remain with the owning domain where it requires business knowledge.

### 47\. Continuous financial reporting

Vimbai's requirement that users can access financial statements at any minute, hour, day or year without waiting for accounting period closure must be supported.

Ledger Core

Commits an authorised transaction

Accounting

Produces or updates authoritative financial projections

Events

Distributes source revision and invalidation information

### Cache

Invalidates obsolete results and reuses valid snapshots

Balance sheet

Income statement

Cash flow statement

Trial balance

General ledger view

Financial dashboards

The exact ordering between projection updates and event publication must be established by the authoritative transaction and application contracts.

Cache must never serve an obsolete statement as current merely because an invalidation event has not arrived.

### 48\. Monetary integrity

Cached financial information must preserve:

* Exact monetary values.

* Currency identities.

* Applicable precision.

* Source snapshots.

* Rounding policy references.

* Accounting policy revisions.

* Provenance.

Vimbai's established `vimbai_common::Money` and six-decimal monetary wire policy must be reused.

Cache must not convert authoritative monetary amounts to floating-point values for storage convenience.

### PART XXXII — IMMUTABLE AND HISTORICAL CACHING

### 49\. Version-addressed historical information

```text
src/snapshots/
├── mod.rs
├── snapshot_reference.rs
├── snapshot_cache_key.rs
├── snapshot_context.rs
├── snapshot_validation.rs
├── immutable_entry.rs
├── historical_result.rs
├── snapshot_dependency.rs
├── snapshot_retention_binding.rs
└── snapshot_verification.rs
```

A statement associated with a specific immutable ledger snapshot may remain reusable even after later transactions commit.

However, an historical statement must remain clearly distinguishable from the latest available statement.

Cache does not own or create authoritative ledger snapshots.

### PART XXXIII — DOCUMENT CACHING

### 50\. Document acceleration

```text
src/document_binding/
├── mod.rs
├── document_reference.rs
├── document_revision_binding.rs
├── metadata_cache_binding.rs
├── preview_cache_binding.rs
├── thumbnail_cache_binding.rs
├── extracted_text_cache_binding.rs
├── document_access_binding.rs
└── document_invalidation.rs
```

Documents and applicable multimodal processing components remain authoritative for document storage, rendering, extraction and OCR.

Cache may reuse authorised derived results.

Original documents and irreplaceable OCR evidence must not exist exclusively inside an evictable cache.

### PART XXXIV — REFERENCE DATA

### 51\. Frequently accessed reference information

```text
src/reference_data/
├── mod.rs
├── reference_descriptor.rs
├── reference_version.rs
├── reference_source.rs
├── reference_snapshot.rs
├── reference_freshness.rs
├── reference_refresh.rs
└── reference_invalidation.rs
```

Potential cached information includes currency definitions, exchange-rate observations, jurisdiction metadata, classification catalogues, locale information and organisation metadata.

The authoritative source remains responsible for defining and updating those records.

### PART XXXV — SERIALIZATION AND COMPRESSION

### 52\. Efficient cached representations

```text
src/representation/
├── mod.rs
├── representation_descriptor.rs
├── representation_version.rs
├── serialization_binding.rs
├── compression_binding.rs
├── decompression_binding.rs
├── compression_policy.rs
├── compression_threshold.rs
├── decompression_budget.rs
├── representation_integrity.rs
└── representation_verification.rs
```

Cache may select compressed or uncompressed representations according to resource policies.

It should reuse approved serialization and compression libraries or shared infrastructure.

Compression must not introduce numerical precision loss, excessive CPU usage or unbounded decompression.

### PART XXXVI — ZERO-TRUST SECURITY

### 53\. Cache-specific security controls

```text
src/security/
├── mod.rs
├── cache_security_context.rs
├── trusted_producer_binding.rs
├── trusted_consumer_binding.rs
│
├── authorisation/
│   ├── mod.rs
│   ├── read_authorisation.rs
│   ├── write_authorisation.rs
│   ├── invalidation_authorisation.rs
│   ├── clear_authorisation.rs
│   ├── configuration_authorisation.rs
│   └── administrative_authorisation.rs
│
├── controls/
│   ├── mod.rs
│   ├── access_control_binding.rs
│   ├── scope_guard.rs
│   ├── cache_poisoning_guard.rs
│   ├── key_collision_guard.rs
│   ├── stale_authority_guard.rs
│   ├── malicious_value_guard.rs
│   ├── replay_guard.rs
│   └── resource_abuse_guard.rs
│
└── protection/
    ├── mod.rs
    ├── encryption_binding.rs
    ├── integrity_binding.rs
    ├── signature_binding.rs
    ├── secret_reference_binding.rs
    ├── key_rotation_binding.rs
    └── security_evidence.rs
```

### 54\. Cache poisoning prevention

Cache poisoning occurs when an unauthorised or incorrect value is inserted and subsequently treated as trustworthy.

The crate must prevent:

* Arbitrary callers impersonating authoritative data producers.

* Cross-Book key collisions.

* Unauthorised overwriting of financial projections.

* Older revisions replacing newer entries.

* Invalid schemas entering trusted namespaces.

* Unauthorised manipulation of expiration times.

* Maliciously oversized cached values.

* Reuse of information after applicable permissions are revoked.

The current generic JSON write operation must not become an unrestricted way to modify trusted internal cache namespaces.

### PART XXXVII — PRIVACY

### 55\. Confidential cache management

```text
src/privacy/
├── mod.rs
├── cache_data_classification.rs
├── sensitivity_policy.rs
├── cacheability_policy.rs
├── data_minimisation.rs
├── visibility_context.rs
├── redaction_binding.rs
├── retention_binding.rs
├── data_residency_binding.rs
├── personal_data_invalidation.rs
├── permission_revocation_binding.rs
├── secure_removal_binding.rs
└── privacy_verification.rs
```

| Information                      | Proposed default policy                              |
| -------------------------------- | ---------------------------------------------------- |
| Public reference information     | Cacheable                                            |
| Personal financial statements    | Restricted scoped caching                            |
| Payroll information              | Confidential scoped caching                          |
| Authentication passwords         | Never cache                                          |
| Private cryptographic keys       | Never cache as ordinary values                       |
| Recovery codes                   | Never cache as ordinary values                       |
| Raw payment security credentials | Never cache                                          |
| Authorisation decisions          | Only under explicit authoritative security contracts |
| Biometric information            | Restricted or prohibited according to policy         |

Cache must not retain sensitive information merely because it was previously accessible.

Physical deletion requirements must account for persistent storage, replicas and backup policies. Logical invalidation alone is insufficient.

### PART XXXVIII — TENANT AND BOOK ISOLATION

### 56\. Multi-organisation isolation

```text
src/isolation/
├── mod.rs
├── isolation_context.rs
├── tenant_scope_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
├── user_scope_binding.rs
├── request_scope_binding.rs
├── installation_scope_binding.rs
├── public_namespace.rs
├── scoped_backend.rs
├── scoped_capacity.rs
├── scoped_statistics.rs
├── cross_scope_guard.rs
└── isolation_verification.rs
```

One organisation must not be able to retrieve another organisation's cached information by guessing its key.

A shared public namespace may be used only for information explicitly classified as shareable.

One organisation's cache usage must not exhaust the resources required by all other organisations.

### PART XXXIX — CONCURRENCY

### 57\. Concurrent cache correctness

```text
src/concurrency/
├── mod.rs
├── concurrency_context.rs
├── expected_generation.rs
├── expected_revision.rs
├── conditional_write.rs
├── conditional_remove.rs
├── atomic_replacement.rs
├── entry_claim.rs
├── capacity_reservation.rs
├── access_tracking.rs
├── counter_aggregation.rs
├── fencing_binding.rs
├── conflict_resolution.rs
└── concurrency_verification.rs
```

| Concurrent scenario                                | Required outcome                            |
| -------------------------------------------------- | ------------------------------------------- |
| Two writers insert the same key                    | One canonical entry                         |
| Reader encounters expired entry during replacement | New replacement is not accidentally deleted |
| Old refresh finishes after new refresh             | Old result cannot overwrite newer revision  |
| Two workers reserve remaining capacity             | Resource budget remains valid               |
| Clear occurs during source loading                 | Old generation cannot become visible again  |
| Multiple replicas increment metrics                | No misleading lost-update behaviour         |
| Permission revoked during loading                  | Applicable access decision revalidated      |
| Eviction races with entry replacement              | Conditional eviction protects replacement   |
| Many readers encounter same miss                   | Compatible requests may share a load        |

Safe Rust prevents certain memory-safety defects, but it does not automatically prevent these logical races.

### PART XL — IDEMPOTENCY

### 58\. Duplicate-safe cache operations

```text
src/idempotency/
├── mod.rs
├── operation_identity.rs
├── invalidation_idempotency.rs
├── refresh_idempotency.rs
├── bulk_operation_idempotency.rs
├── event_idempotency.rs
├── generation_transition_guard.rs
├── duplicate_operation.rs
└── idempotency_verification.rs
```

Repeated invalidation events must not produce incorrect cache state.

Idempotency contracts must distinguish harmless repeated operations from conflicting requests.

Cache must not duplicate the durable financial idempotency mechanisms owned by Ledger Core.

### PART XLI — EVENTS INTEGRATION

### 59\. Event-driven invalidation

```text
src/event_binding/
├── mod.rs
├── event_subscription_binding.rs
├── source_event_mapping.rs
├── invalidation_event_mapping.rs
├── revision_event_mapping.rs
├── policy_event_mapping.rs
├── permission_event_mapping.rs
├── event_checkpoint_binding.rs
├── event_replay_binding.rs
├── event_ordering_binding.rs
├── missed_event_reconciliation.rs
└── event_verification.rs
```

Events shall own event transport, streaming, subscriptions and replay.

Cache shall own how authoritative changes affect cache validity.

### 60\. Cache-owned events

```text
src/events/
├── mod.rs
├── entry_admitted.rs
├── entry_invalidated.rs
├── entry_expired.rs
├── entry_evicted.rs
├── namespace_cleared.rs
├── generation_changed.rs
├── backend_degraded.rs
├── cache_pressure_detected.rs
├── cache_corruption_detected.rs
└── publication_binding.rs
```

Routine cache hits should not necessarily produce durable individual events.

High-frequency operational measurements should use efficient metrics infrastructure rather than overwhelm Events or Audit.

### PART XLII — OFFLINE-FIRST CACHING

### 61\. Offline cache continuity

```text
src/offline/
├── mod.rs
├── offline_cache_context.rs
├── offline_cache_policy.rs
├── local_cache_binding.rs
├── persistent_cache_binding.rs
├── offline_freshness.rs
├── offline_source_revision.rs
├── offline_snapshot_reference.rs
├── offline_authority_binding.rs
├── deferred_refresh.rs
├── deferred_invalidation.rs
├── reconnect_reconciliation.rs
└── offline_verification.rs
```

Offline Vimbai

Cache and authoritative local storage remain distinct.

Locally committed transactions

Authoritative local ledger

Previously calculated reports

Reusable with snapshot evidence

Remote exchange rates

Last observed values

Remote organisation changes

Awaiting synchronisation

Unverified remote permissions

Restricted by security policy

An offline device may hold authoritative local financial records and cached derived information simultaneously.

Offline Sync owns replication and reconciliation of authoritative records.

Cache may discard and reconstruct its derived entries without compromising offline financial integrity.

### PART XLIII — DISTRIBUTED CACHING

### 62\. Multi-node cache infrastructure

```text
src/distributed/
├── mod.rs
├── distributed_cache_context.rs
├── distributed_cache_policy.rs
│
├── partitioning/
│   ├── mod.rs
│   ├── partition_descriptor.rs
│   ├── partition_key.rs
│   ├── partition_mapping.rs
│   ├── partition_selection.rs
│   └── partition_rebalancing_binding.rs
│
├── coordination/
│   ├── mod.rs
│   ├── topology_binding.rs
│   ├── membership_binding.rs
│   ├── ownership_binding.rs
│   ├── lease_binding.rs
│   ├── fencing_binding.rs
│   └── authority_transition.rs
│
├── replication/
│   ├── mod.rs
│   ├── replica_descriptor.rs
│   ├── replica_policy.rs
│   ├── replica_freshness.rs
│   ├── replica_invalidation.rs
│   └── replication_provider_binding.rs
│
└── verification/
    ├── mod.rs
    ├── partition_verification.rs
    ├── replica_verification.rs
    ├── split_brain_guard.rs
    └── distributed_verification.rs
```

Runtime and appropriate infrastructure adapters shall own node discovery, coordination, leases, worker placement and general distributed infrastructure.

Cache shall own partitioning semantics for cached information and applicable coherence requirements.

It must not implement another distributed consensus protocol.

### 63\. Distributed architecture

Node A

Local cache

Node B

Local cache

Node C

Local cache

Shared cache infrastructure

Scoped partitions and coherence policies

Authoritative data services

Committed source revisions and snapshots

Invalidation and revision evidence must propagate through the appropriate infrastructure.

Distributed cache availability must not be confused with authoritative financial availability.

### PART XLIV — FEDERATION

### 64\. Sovereign cache boundaries

```text
src/federation/
├── mod.rs
├── federation_context.rs
├── federated_source_reference.rs
├── federated_cache_policy.rs
├── exchange_agreement_binding.rs
├── source_authority_validation.rs
├── remote_revision_binding.rs
├── disclosure_validation.rs
├── residency_validation.rs
├── federated_invalidation.rs
└── federation_verification.rs
```

Independent Vimbai installations should be able to reuse authorised federated information without requiring a single central global cache.

Private financial data must not be copied between installations merely for performance convenience.

Federated cache reuse requires appropriate authority, source provenance, disclosure permission and freshness evidence.

### PART XLV — RESOURCE ADAPTATION

### 65\. Hardware-aware cache operation

```text
src/resources/
├── mod.rs
├── resource_context.rs
├── resource_budget_binding.rs
├── memory_pressure_binding.rs
├── storage_pressure_binding.rs
├── cpu_budget_binding.rs
├── network_budget_binding.rs
├── energy_budget_binding.rs
├── resource_reservation.rs
├── resource_release.rs
└── resource_verification.rs

src/adaptation/
├── mod.rs
├── adaptation_policy.rs
├── workload_characteristics.rs
├── adaptive_capacity.rs
├── adaptive_admission.rs
├── adaptive_eviction.rs
├── adaptive_ttl.rs
├── adaptive_compression.rs
├── adaptive_refresh.rs
└── adaptation_evidence.rs
```

Cache should reduce unnecessary refreshes and memory usage on constrained hardware.

Runtime remains responsible for system-wide resource discovery and allocation.

Cache consumes those resource budgets and manages its own entries accordingly.

### 66\. Deployment scale

Offline mobile deviceSmall memory cache and optional persistent derived data

Desktop installationLarger local cache and reusable financial reports

Self-hosted organisationShared cache across authorised services

Enterprise clusterPartitioned cache, resource isolation and distributed coherence

Global federationIndependent caches with authorised information exchange

The same crate should support these deployment profiles without requiring every subsystem to initialise on every device.

### PART XLVI — BACKPRESSURE

### 67\. Overload protection

```text
src/backpressure/
├── mod.rs
├── cache_pressure.rs
├── admission_pressure.rs
├── loading_pressure.rs
├── eviction_pressure.rs
├── refresh_pressure.rs
├── queue_budget_binding.rs
├── scoped_throttling.rs
├── overload_policy.rs
├── cache_bypass_policy.rs
├── load_shedding.rs
└── pressure_recovery.rs
```

The cache must not become a denial-of-service amplifier.

Under overload, it may reject optional admissions, defer warming, reduce refresh activity or bypass affected namespaces according to policy.

Authoritative source fallback must also respect resource budgets; an unavailable cache must not cause uncontrolled database traffic.

### PART XLVII — RESILIENCE

### 68\. Failure isolation

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── backend_unavailable.rs
├── source_unavailable.rs
├── degraded_cache.rs
├── cache_bypass.rs
├── tier_failover.rs
├── circuit_breaker_binding.rs
├── bulkhead_binding.rs
├── stale_fallback_policy.rs
├── cold_cache_recovery.rs
└── resilience_verification.rs
```

| Failure                          | Required behaviour                                         |
| -------------------------------- | ---------------------------------------------------------- |
| Memory cache lost                | Reconstruct reusable information                           |
| Persistent cache corrupted       | Quarantine affected entries                                |
| Shared cache unavailable         | Use permitted local tiers or authoritative source          |
| Authoritative source unavailable | Return explicit unavailable or permitted historical result |
| Cache invalidation delayed       | Validate applicable source revision                        |
| Node crashes                     | Recover or discard affected cache state                    |
| Network partition                | Do not fabricate global freshness                          |
| Organisation overload            | Isolate affected namespace or tenant                       |
| Resource budget exhausted        | Reject optional admission or evict eligible entries        |
| Entire cache destroyed           | Preserve authoritative financial information               |

### PART XLVIII — RECOVERY

### 69\. Recoverable cache lifecycle

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_policy.rs
├── recovery_plan.rs
├── interrupted_admission.rs
├── interrupted_eviction.rs
├── interrupted_refresh.rs
├── incomplete_invalidation.rs
├── expired_claim_recovery.rs
├── generation_reconciliation.rs
├── index_reconstruction.rs
├── counter_reconciliation.rs
├── persistent_cache_recovery.rs
└── recovery_verification.rs
```

Cache recovery should generally prefer reconstructing derived information from authoritative sources rather than attempting to preserve questionable cached state.

Irreplaceable financial records must remain outside this recovery model.

### PART XLIX — INTEGRITY AND CORRUPTION

### 70\. Cached data verification

```text
src/integrity/
├── mod.rs
├── entry_integrity.rs
├── key_integrity.rs
├── value_integrity.rs
├── metadata_integrity.rs
├── schema_integrity.rs
├── revision_integrity.rs
├── checksum_binding.rs
├── authenticated_integrity_binding.rs
├── corruption_detection.rs
├── corrupted_entry_quarantine.rs
└── integrity_verification.rs
```

Checksums may detect accidental corruption.

Where malicious modification is a concern, appropriate authenticated integrity protection must be used through approved security infrastructure.

A checksum alone does not prove that cached financial information is authoritative.

### PART L — PERSISTENCE

### 71\. Cache-specific storage contracts

```text
src/storage/
├── mod.rs
├── entry_record.rs
├── namespace_record.rs
├── generation_record.rs
├── dependency_record.rs
├── expiration_record.rs
├── access_metadata_record.rs
├── counter_record.rs
├── checkpoint_record.rs
├── repository_contract.rs
├── uniqueness_requirements.rs
├── index_requirements.rs
├── transaction_binding.rs
├── conditional_update_binding.rs
└── storage_verification.rs
```

The database adapter must support the cache's required storage capabilities, including:

* Scoped indexed key lookup.

* Unique entry identity.

* Conditional replacement and removal.

* Atomic capacity reservations where required.

* Efficient expiration queries.

* Efficient generation cleanup.

* Stable administrative pagination.

* Concurrent counter aggregation.

These are storage requirements, not a proposal to duplicate the database adapter.

### PART LI — MAINTENANCE

### 72\. Cache housekeeping

```text
src/maintenance/
├── mod.rs
├── maintenance_policy.rs
├── expired_entry_cleanup.rs
├── obsolete_generation_cleanup.rs
├── orphaned_entry_cleanup.rs
├── dependency_index_cleanup.rs
├── counter_maintenance.rs
├── integrity_scan.rs
├── capacity_reconciliation.rs
├── maintenance_checkpoint.rs
└── maintenance_receipt.rs
```

Maintenance must be incremental, cancellable and resource-aware.

A background cleanup operation must not unnecessarily block all foreground cache access.

### PART LII — CACHE STATISTICS

### 73\. Expansion of existing counters

```text
src/statistics/
├── mod.rs
├── cache_counters.rs
├── hit_counter.rs
├── miss_counter.rs
├── eviction_counter.rs
├── write_counter.rs
├── expiration_counter.rs
├── invalidation_counter.rs
├── rejection_counter.rs
├── negative_hit_counter.rs
├── stale_hit_counter.rs
├── backend_failure_counter.rs
├── byte_statistics.rs
├── namespace_statistics.rs
├── tenant_statistics.rs
├── tier_statistics.rs
├── counter_aggregation.rs
├── counter_epoch.rs
└── statistics_snapshot.rs
```

Existing hits, misses, evictions and sets shall be preserved through compatibility mappings.

Additional statistics should distinguish valid hits, stale results, negative hits, backend failures and intentional bypasses.

Metrics must not become a bottleneck on every cache read.

### PART LIII — PERFORMANCE ANALYTICS

### 74\. Cache effectiveness

```text
src/performance/
├── mod.rs
├── hit_rate.rs
├── byte_hit_rate.rs
├── lookup_latency.rs
├── loading_latency.rs
├── eviction_cost.rs
├── refresh_cost.rs
├── source_load_reduction.rs
├── memory_efficiency.rs
├── storage_efficiency.rs
├── computation_reuse.rs
├── cost_effectiveness.rs
└── performance_report.rs
```

The conventional cache hit rate is:

\\text{Hit rate}=\\frac{\\text{Hits}}{\\text{Hits}+\\text{Misses}}\\times100

When there have been no reads, the rate should be explicitly identified as unavailable or undefined, while preserving legacy response compatibility where necessary.

### 75\. Illustrative performance impact

### Cache performance simulator

Illustrative sequential lookup model, excluding concurrency and queueing effects

Cache hit rate

90%

Authoritative source latency

100 ms

Cache lookup latency

2 ms

Requests per minute

10,000

Average lookup latency

### 12.0 ms

Source requests avoided/min

### 9,000

Without cache

100.0 ms

With cache

12.0 ms

Estimated source traffic reduction: 90%. Actual results require benchmarks.

A high hit rate alone does not establish correctness or performance.

A cache returning outdated financial information quickly is worse than an authoritative query returning correct information more slowly.

### PART LIV — OBSERVABILITY

### 76\. Operational diagnostics

```text
src/observability/
├── mod.rs
├── lookup_metrics.rs
├── admission_metrics.rs
├── eviction_metrics.rs
├── invalidation_metrics.rs
├── freshness_metrics.rs
├── loading_metrics.rs
├── refresh_metrics.rs
├── capacity_metrics.rs
├── backend_metrics.rs
├── concurrency_metrics.rs
├── tracing_binding.rs
└── diagnostics_binding.rs

src/health/
├── mod.rs
├── cache_health.rs
├── backend_health.rs
├── namespace_health.rs
├── coherence_health.rs
├── resource_health.rs
├── degraded_state.rs
├── readiness.rs
└── health_report.rs
```

Observability must avoid recording confidential cached values, raw authentication credentials or sensitive financial query parameters.

### 77\. Illustrative cache administration dashboard

### Vimbai Cache

Illustrative operational data

Hit rate

### 94.2%

Live entries

### 248,500

Memory utilisation

### 68%

Average lookup

### 1.8 ms

Resource utilisation

Memory

68%

Persistent cache

42%

Shared cache

76%

Cache hit-rate trend

The Admin crate and presentation layers shall own administrative interfaces. Cache supplies authorised operational information.

### PART LV — ADMINISTRATION

### 78\. Authorised cache management

```text
src/administration/
├── mod.rs
├── administrative_context.rs
├── namespace_inspection.rs
├── backend_inspection.rs
├── capacity_configuration.rs
├── policy_configuration.rs
├── namespace_clear.rs
├── scoped_invalidation.rs
├── maintenance_request.rs
├── diagnostic_request.rs
└── administrative_receipt.rs
```

Administrators may inspect cache health, configure authorised resource policies and invalidate affected namespaces.

Cache administration must not allow unrestricted access to private cached values.

### PART LVI — INTELLIGENCE INTEGRATION

### 79\. Adaptive optimisation

```text
src/intelligence_binding/
├── mod.rs
├── access_pattern_signal.rs
├── workload_pattern_signal.rs
├── reuse_prediction_signal.rs
├── warming_recommendation.rs
├── admission_recommendation.rs
├── eviction_recommendation.rs
├── resource_recommendation.rs
├── recommendation_validation.rs
└── optimisation_feedback.rs
```

Intelligence may recommend improvements to cache admission, warming, capacity allocation and refresh behaviour.

Cache must remain fully functional without AI.

Deterministic correctness, security and financial freshness requirements must not be overridden by optimisation recommendations.

### PART LVII — ALERTS AND NOTIFICATIONS

### 80\. Operational communication bindings

```text
src/alert_binding/
├── mod.rs
├── cache_pressure_signal.rs
├── backend_failure_signal.rs
├── coherence_failure_signal.rs
├── corruption_signal.rs
├── resource_exhaustion_signal.rs
└── recovery_signal.rs
```

Cache produces operational signals.

Alerts determines whether those signals require attention. Notifications determines how authorised recipients should be informed.

Cache shall not implement its own alert engine, inbox, email delivery or notification preferences.

### PART LVIII — EVIDENCE AND AUDIT

### 81\. Traceable cache operations

```text
src/evidence/
├── mod.rs
├── source_provenance.rs
├── entry_provenance.rs
├── admission_evidence.rs
├── invalidation_evidence.rs
├── generation_evidence.rs
├── administrative_evidence.rs
├── security_evidence.rs
├── corruption_evidence.rs
└── evidence_manifest.rs

src/audit_binding/
├── mod.rs
├── administrative_operation_binding.rs
├── security_incident_binding.rs
├── policy_change_binding.rs
├── invalidation_evidence_binding.rs
└── audit_publication_binding.rs
```

Not every cache read requires permanent audit evidence.

Material administrative operations, security incidents and integrity failures should be traceable according to applicable policy.

Cache shall not maintain an independent financial audit ledger.

### PART LIX — CONFIGURATION AND POLICIES

### 82\. Versioned cache policies

```text
src/policies/
├── mod.rs
├── cache_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── admission_policy.rs
│   ├── expiration_policy.rs
│   ├── eviction_policy.rs
│   ├── invalidation_policy.rs
│   └── refresh_policy.rs
│
├── consistency/
│   ├── mod.rs
│   ├── freshness_policy.rs
│   ├── coherence_policy.rs
│   ├── snapshot_policy.rs
│   └── stale_result_policy.rs
│
├── resources/
│   ├── mod.rs
│   ├── capacity_policy.rs
│   ├── compression_policy.rs
│   ├── warming_policy.rs
│   └── backpressure_policy.rs
│
└── governance/
    ├── mod.rs
    ├── cacheability_policy.rs
    ├── isolation_policy.rs
    ├── privacy_policy_binding.rs
    ├── security_policy_binding.rs
    └── retention_policy_binding.rs
```

Each policy type must have one canonical implementation. Subsystems consume or re-export those definitions rather than create competing policy types.

### 83\. External configuration catalogue

```text
cache/policies/
├── policy.schema.json
├── admission/
├── expiration/
├── eviction/
├── invalidation/
├── freshness/
├── coherence/
├── capacity/
├── compression/
├── refresh/
├── warming/
├── privacy/
├── isolation/
└── recovery/
```

No arbitrary universal capacity, TTL, refresh interval or eviction threshold should be permanently hardcoded.

Nevertheless, configurable resource limits and safe initial defaults are necessary.

### PART LX — BOOK AND DEPLOYMENT PROFILES

### 84\. Universal Book support

```text
cache/profiles/
├── profile.schema.json
│
├── deployment/
│   ├── embedded.json
│   ├── mobile_offline.json
│   ├── desktop_local.json
│   ├── single_server.json
│   ├── enterprise_cluster.json
│   ├── distributed.json
│   └── federated.json
│
├── workloads/
│   ├── reference_data.json
│   ├── financial_reporting.json
│   ├── interactive_queries.json
│   ├── document_previews.json
│   ├── computation_results.json
│   └── high_frequency_reads.json
│
└── books/
    ├── personal.json
    ├── household.json
    ├── community.json
    ├── sole_trader.json
    ├── partnership.json
    ├── company.json
    ├── cooperative.json
    ├── nonprofit.json
    ├── government.json
    ├── international.json
    └── custom/
```

Book profiles are illustrative configurations referencing authoritative Book capabilities.

Cache must not introduce a competing Book registry or require a new Rust implementation for each Book type.

### PART LXI — MONETIZATION BOUNDARIES

### 85\. Commercial capability integration

```text
src/entitlement_binding/
├── mod.rs
├── cache_capability_binding.rs
├── managed_cache_entitlement.rs
├── managed_storage_entitlement.rs
├── distributed_cache_entitlement.rs
├── usage_measurement_binding.rs
└── entitlement_verification.rs
```

Vimbai Personal Basic should be capable of using local caching without requiring cloud services or managed storage.

Optional managed enterprise caching infrastructure may be governed by Monetization.

Cache must not implement subscription pricing, commercial billing or payment processing.

Fundamental correctness and local resource management must not depend on purchasing a premium cache feature.

### PART LXII — SIMULATION

### 86\. Cache strategy simulation

```text
src/simulation/
├── mod.rs
├── simulation_context.rs
├── simulated_clock.rs
├── simulated_workload.rs
├── simulated_backend.rs
├── access_trace.rs
├── admission_simulation.rs
├── eviction_simulation.rs
├── capacity_simulation.rs
├── failure_simulation.rs
├── coherence_simulation.rs
└── simulation_report.rs
```

Simulation should allow different eviction strategies, capacities and workload characteristics to be compared without altering production financial information.

### PART LXIII — WORKLOAD EXECUTION

### 87\. Runtime integration

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── loading_workload.rs
├── refresh_workload.rs
├── warming_workload.rs
├── eviction_workload.rs
├── expiration_workload.rs
├── invalidation_workload.rs
├── maintenance_workload.rs
├── recovery_workload.rs
├── resource_requirements.rs
├── checkpoint_contract.rs
├── cancellation_contract.rs
└── runtime_binding.rs
```

Cache declares workload requirements.

Runtime owns worker execution, scheduling, cancellation infrastructure and system-wide resource allocation.

### PART LXIV — PORTABILITY

### 88\. Cache export and reconstruction

```text
src/portability/
├── mod.rs
├── configuration_export.rs
├── configuration_import.rs
├── namespace_manifest.rs
├── cache_seed_manifest.rs
├── authorised_seed_import.rs
├── source_revision_validation.rs
├── compatibility_validation.rs
└── reconstruction_receipt.rs
```

Cache configuration and permitted reusable seed data may be portable between compatible installations.

However, importing cached information must not automatically establish that it is current or authorised.

Ordinary financial backups must remain independent of cache exports.

### PART LXV — LEGACY MIGRATION

### 89\. Existing source migration

| Existing component | Proposed destination                                                |
| ------------------ | ------------------------------------------------------------------- |
| src/lib.rs         | Stable exports and crate boundaries                                 |
| src/cache.rs       | Engine, storage, expiration, eviction, statistics and compatibility |
| ENTRY              | storage/entry_record.rs                                             |
| COUNTS             | storage/counter_record.rs                                           |
| MAX_SIZE           | Compatibility capacity profile                                      |
| DEFAULT_TTL        | Compatibility expiration profile                                    |

### 90\. Existing function migration

| Existing function | Proposed destination                       |
| ----------------- | ------------------------------------------ |
| read()            | engine/operations/get.rs                   |
| write()           | engine/operations/put.rs                   |
| remove()          | engine/operations/remove.rs                |
| clear()           | engine/operations/clear.rs                 |
| cache_totals()    | statistics/                                |
| counts()          | Counter repository binding                 |
| count_up()        | Concurrent counter aggregation             |
| entries()         | Indexed storage and administrative queries |
| answer()          | Typed outcome and compatibility projection |
| remaining()       | Expiration evaluation                      |
| oldest_touched()  | Recency index and statistics               |

### 91\. Persistent record migration

```text
src/migration/
├── mod.rs
├── legacy_cache_entry.rs
├── legacy_cache_counter.rs
├── legacy_key.rs
├── legacy_value.rs
├── legacy_timestamp.rs
├── legacy_expiration.rs
├── legacy_capacity.rs
├── legacy_scope.rs
├── duplicate_key_reconciliation.rs
├── counter_reconciliation.rs
├── namespace_assignment.rs
├── generation_assignment.rs
├── unverified_source_revision.rs
├── obsolete_entry_discard.rs
├── migration_validation.rs
└── migration_receipt.rs
```

Legacy entries do not contain authoritative source revision evidence.

They must not automatically be promoted into strict financial cache namespaces.

Where safe reconstruction is possible, discarding legacy derived entries and rebuilding them from authoritative sources may be preferable to migrating uncertain information.

### PART LXVI — COMPATIBILITY

### 92\. Existing consumer preservation

```text
src/compatibility/
├── mod.rs
├── legacy_cache_exports.rs
├── legacy_read_contract.rs
├── legacy_write_contract.rs
├── legacy_remove_contract.rs
├── legacy_clear_contract.rs
├── legacy_statistics_contract.rs
├── legacy_json_value.rs
├── legacy_ttl_mapping.rs
├── legacy_capacity_mapping.rs
├── legacy_route_binding.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_verification.rs
```

Existing consumers must be reconciled before removing or changing public exports.

Compatibility must not permanently preserve insecure clock manipulation, uncontrolled resource policies or misleading cache freshness.

### PART LXVII — MACHINE-READABLE CONTRACTS

### 93\. Contract catalogue

```text
cache/contracts/
├── cache-entry.schema.json
├── cache-key.schema.json
├── cache-value.schema.json
├── cache-namespace.schema.json
├── cache-descriptor.schema.json
├── cache-context.schema.json
├── cache-policy.schema.json
├── cache-backend.schema.json
├── backend-capability.schema.json
├── cache-tier.schema.json
├── cache-generation.schema.json
├── source-revision.schema.json
├── source-snapshot.schema.json
├── cache-dependency.schema.json
├── freshness-requirement.schema.json
├── freshness-evidence.schema.json
├── admission-policy.schema.json
├── admission-decision.schema.json
├── capacity-budget.schema.json
├── eviction-policy.schema.json
├── eviction-receipt.schema.json
├── expiration-policy.schema.json
├── invalidation-request.schema.json
├── invalidation-receipt.schema.json
├── coherence-policy.schema.json
├── load-request.schema.json
├── load-result.schema.json
├── refresh-request.schema.json
├── warming-plan.schema.json
├── negative-entry.schema.json
├── cache-outcome.schema.json
├── cache-receipt.schema.json
├── cache-statistics.schema.json
├── cache-health.schema.json
├── cache-profile.schema.json
├── cache-evidence.schema.json
└── migration-receipt.schema.json
```

Each contract must define its ownership, scope, version, required fields, invariants, validation rules, failure semantics and compatibility requirements.

### PART LXVIII — TESTING

### 94\. Comprehensive verification structure

```text
cache/tests/
├── conformance/
├── integration/
├── foundation/
├── engine/
├── registry/
├── namespaces/
├── keys/
├── values/
├── tiers/
├── backends/
│   ├── memory/
│   ├── store/
│   └── external/
├── strategies/
├── admission/
├── capacity/
├── eviction/
├── expiration/
├── time/
├── freshness/
├── invalidation/
├── generations/
├── dependencies/
├── tags/
├── coherence/
├── loading/
├── singleflight/
├── negative/
├── refresh/
├── warming/
├── prefetch/
├── query_cache/
├── computation/
├── financial/
├── snapshots/
├── document_binding/
├── reference_data/
├── representation/
├── security/
├── privacy/
├── isolation/
├── concurrency/
├── idempotency/
├── event_binding/
├── offline/
├── distributed/
├── federation/
├── resources/
├── adaptation/
├── backpressure/
├── resilience/
├── recovery/
├── integrity/
├── storage/
├── maintenance/
├── statistics/
├── performance/
├── observability/
├── administration/
├── policies/
├── simulation/
├── portability/
├── migration/
├── compatibility/
├── property_based/
├── model_based/
├── fault_injection/
└── scale/
```

### 95\. Mandatory acceptance criteria

| Scenario                              | Required result                                  |
| ------------------------------------- | ------------------------------------------------ |
| Empty cache                           | Authoritative operation remains correct          |
| Valid entry                           | Correct value returned                           |
| Expired entry                         | Not returned as fresh                            |
| Changed ledger revision               | Obsolete current-balance cache rejected          |
| Immutable historical snapshot         | Reusable under applicable policy                 |
| Duplicate concurrent insertion        | Canonical key uniqueness preserved               |
| Concurrent replacement and expiration | Replacement not accidentally deleted             |
| Clear during active loading           | Old generation cannot reappear                   |
| Missing invalidation event            | Strict freshness still protected                 |
| Duplicate invalidation event          | Correct idempotent outcome                       |
| Clock rollback                        | No unintended lifetime extension                 |
| Extreme TTL                           | Explicit validation without overflow             |
| Oversized value                       | Admission rejected or appropriate policy applied |
| Cached null value                     | Distinguished from miss                          |
| Source unavailable                    | Not treated as authoritative absence             |
| Invalid schema                        | Entry rejected                                   |
| Corrupted entry                       | Quarantined or discarded                         |
| Cross-tenant lookup                   | No information disclosed                         |
| Permission revoked                    | Applicable cached visibility invalidated         |
| Memory exhaustion                     | Controlled resource behaviour                    |
| Cache backend failure                 | Explicit degradation or authorised fallback      |
| Network partition                     | No fabricated global freshness                   |
| More than 100,000 entries             | Correct scoped operations                        |
| Concurrent counters                   | Defined aggregation semantics                    |
| Cache stampede                        | Bounded compatible source loading                |
| Offline operation                     | Local authoritative records preserved            |
| Complete cache destruction            | No committed financial data lost                 |
| Unsafe Rust                           | Prohibited                                       |

### PART LXIX — BENCHMARKS

### 96\. Performance verification

```text
cache/benches/
├── indexed_lookup.rs
├── memory_lookup.rs
├── persistent_lookup.rs
├── shared_lookup.rs
├── concurrent_reads.rs
├── concurrent_writes.rs
├── key_construction.rs
├── serialization.rs
├── compression.rs
├── admission.rs
├── weighted_eviction.rs
├── lru_eviction.rs
├── expiration.rs
├── generation_invalidation.rs
├── dependency_invalidation.rs
├── singleflight_loading.rs
├── cache_stampede.rs
├── financial_snapshot_lookup.rs
├── counter_aggregation.rs
├── tenant_isolation.rs
├── distributed_coherence.rs
├── cold_cache_recovery.rs
└── constrained_device.rs
```

Benchmarks must measure more than hit rate.

Required measurements include tail latency, memory consumption, storage amplification, CPU usage, source load reduction, invalidation delay, contention, recovery time and performance under overload.

Actual performance objectives must be established through measured evidence rather than arbitrary global promises.

### PART LXX — FUNDAMENTAL GUARANTEES

### 97\. Required engineering characteristics

| Guarantee             | Cache interpretation                                                             |
| --------------------- | -------------------------------------------------------------------------------- |
| Atomicity             | Required cache state transitions remain consistent                               |
| Consistency           | Entries satisfy their declared freshness and coherence contracts                 |
| Isolation             | Tenant, Book and recipient visibility boundaries remain protected                |
| Durability            | Required persistent cache metadata survives applicable failures                  |
| Immutability          | Immutable source-version entries cannot silently change meaning                  |
| Determinism           | Equivalent inputs and policies produce equivalent cache decisions where required |
| Idempotency           | Duplicate invalidations and logical operations remain safe                       |
| Traceability          | Material cached information has source provenance                                |
| Recoverability        | Cache state can be reconstructed                                                 |
| Confidentiality       | Cached information remains appropriately protected                               |
| Resource adaptability | Cache respects actual deployment capacity                                        |
| Extensibility         | New namespaces and backends require no engine rewrite                            |
| Financial integrity   | Cached values cannot fabricate financial truth                                   |
| Temporal correctness  | Expiration and freshness remain distinct                                         |
| Failure isolation     | Cache failures do not unnecessarily propagate                                    |
| Sovereignty           | Independent installations control their cache infrastructure                     |
| Portability           | Authorised configurations can be migrated                                        |
| Disposability         | Derived entries can be discarded without losing authoritative information        |

Disposability is particularly important. It distinguishes Cache from Ledger Core and authoritative Database storage.

### PART LXXI — DOCUMENTATION

### 98\. Documentation directory

```text
cache/docs/
├── architecture/
│   ├── overview.md
│   ├── platform-boundaries.md
│   ├── cache-engine.md
│   ├── namespace-model.md
│   ├── key-model.md
│   ├── value-model.md
│   ├── multi-tier-caching.md
│   ├── backend-contracts.md
│   ├── caching-strategies.md
│   ├── admission.md
│   ├── capacity-management.md
│   ├── eviction.md
│   ├── expiration.md
│   ├── temporal-correctness.md
│   ├── freshness.md
│   ├── invalidation.md
│   ├── generation-invalidation.md
│   ├── dependency-tracking.md
│   ├── coherence.md
│   ├── source-loading.md
│   ├── singleflight.md
│   ├── negative-caching.md
│   ├── refresh-management.md
│   ├── warming-and-prefetch.md
│   ├── query-caching.md
│   ├── computation-caching.md
│   ├── financial-caching.md
│   ├── snapshot-caching.md
│   ├── document-caching.md
│   ├── representation.md
│   ├── security.md
│   ├── privacy.md
│   ├── tenant-isolation.md
│   ├── concurrency.md
│   ├── idempotency.md
│   ├── events-integration.md
│   ├── offline-caching.md
│   ├── distributed-caching.md
│   ├── federation.md
│   ├── resource-adaptation.md
│   ├── backpressure.md
│   ├── resilience.md
│   ├── recovery.md
│   ├── integrity.md
│   ├── persistence.md
│   ├── statistics.md
│   └── performance.md
│
├── subsystems/
├── files/
├── contracts/
├── schemas/
├── policies/
├── profiles/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 99\. Independent per-file design contracts

Every implementation file shall have an independent engineering contract containing:

```text
PURPOSE
STATUS
SCOPE
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
PUBLIC_CONTRACT
INPUTS
OUTPUTS
STATE_MODEL
STATE_TRANSITIONS
CACHE_INVARIANTS
FRESHNESS_INVARIANTS
COHERENCE_INVARIANTS
MONETARY_INVARIANTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
CONCURRENCY
IDEMPOTENCY
TEMPORAL_REQUIREMENTS
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

No empty module, fabricated performance measurement, placeholder backend or unverified freshness assertion shall satisfy production acceptance.

### PART LXXII — CONSOLIDATED TARGET STRUCTURE

### 100\. Complete proposed Cache crate

```text
rust/crates/platform/cache/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── CACHE-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── policies/
├── profiles/
├── fixtures/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── engine/
│   ├── registry/
│   ├── namespaces/
│   ├── keys/
│   ├── values/
│   ├── tiers/
│   ├── backends/
│   ├── strategies/
│   ├── admission/
│   ├── capacity/
│   ├── eviction/
│   ├── expiration/
│   ├── time/
│   ├── freshness/
│   ├── invalidation/
│   ├── generations/
│   ├── dependencies/
│   ├── tags/
│   ├── coherence/
│   ├── loading/
│   ├── singleflight/
│   ├── negative/
│   ├── refresh/
│   ├── warming/
│   ├── prefetch/
│   ├── query_cache/
│   ├── computation/
│   ├── financial/
│   ├── snapshots/
│   ├── document_binding/
│   ├── reference_data/
│   ├── representation/
│   ├── security/
│   ├── privacy/
│   ├── isolation/
│   ├── concurrency/
│   ├── idempotency/
│   ├── event_binding/
│   ├── events/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── resources/
│   ├── adaptation/
│   ├── backpressure/
│   ├── resilience/
│   ├── recovery/
│   ├── integrity/
│   ├── storage/
│   ├── maintenance/
│   ├── statistics/
│   ├── performance/
│   ├── observability/
│   ├── health/
│   ├── administration/
│   ├── intelligence_binding/
│   ├── alert_binding/
│   ├── evidence/
│   ├── audit_binding/
│   ├── policies/
│   ├── entitlement_binding/
│   ├── simulation/
│   ├── workloads/
│   ├── portability/
│   ├── migration/
│   └── compatibility/
│
├── tests/
├── benches/
└── examples/
```

These are logical subsystem boundaries. Related modules should be consolidated where separate files would duplicate types, algorithms or responsibilities.

The objective is correctness, maintainability and scalability, not maximising the number of files.

### PART LXXIII — IMPLEMENTATION ROADMAP

### 101\. Dependency-first implementation sequence

* Repository reconciliation — Inspect governance documents, API consumers, database capabilities and neighbouring crate contracts.

* Canonical foundations — Establish typed keys, values, namespaces, generations and cache outcomes.

* Immediate correctness fixes — Correct unchecked arithmetic, clock authority, duplicate-key risks and ambiguous outcomes.

* Indexed persistence — Replace full-cache scans with direct scoped lookup and conditional operations.

* Resource management — Implement byte-weighted capacity, admission and efficient eviction.

* Concurrency — Implement generation guards, conditional replacement and concurrent statistics.

* Backend architecture — Preserve the Graph-backed implementation and introduce memory and optional shared backends.

* Freshness and invalidation — Implement source revisions, dependencies, generations and event bindings.

* Source loading — Implement registered authoritative loaders and single-flight processing.

* Financial integration — Establish exact monetary encoding and snapshot-aware financial caching.

* Security and privacy — Enforce producer authority, tenant isolation, sensitivity and revocation policies.

* Offline operation — Establish persistent local cache semantics and reconnect reconciliation.

* Distributed operation — Integrate partitioning, shared backends and coherence infrastructure.

* Resilience — Implement degradation, overload protection and recovery.

* Adaptive optimisation — Introduce refresh, warming, workload adaptation and performance measurement.

* Migration — Reconcile existing records, counters, exports and API contracts.

* Production assurance — Complete independent per-file contracts, conformance testing, fault injection and benchmarks.

### PART LXXIV — ULTIMATE CAPABILITIES

### 102\. Target Cache capabilities

Universal cache engine

Dynamic namespaces

Typed cache values

Canonical cache keys

Multi-tier caching

Request-local caching

In-memory caching

Persistent caching

Shared distributed caching

Pluggable backends

Resource-aware admission

Byte-weighted capacity

Adaptive eviction

LRU and LFU strategies

Configurable expiration

Trusted clock integration

Source-aware freshness

Snapshot consistency

Generation invalidation

Dependency invalidation

Event-driven invalidation

Multi-tier coherence

Single-flight loading

Stampede prevention

Negative caching

Refresh-ahead

Cache warming

Authorised prefetching

Query result caching

Calculation result caching

Financial statement caching

Immutable snapshot caching

Document preview caching

Reference data caching

Exact monetary preservation

Compression integration

Zero-trust security

Cache poisoning protection

Tenant isolation

Book isolation

Privacy protection

Concurrent operations

Idempotent invalidation

Offline-first operation

Distributed coherence

Federated caching

Self-hosting

Adaptive resource management

Energy-aware caching

Backpressure

Failure isolation

Cache bypass

Backend failover

Crash recovery

Corruption detection

Incremental maintenance

Operational statistics

Performance analytics

Administrative controls

Independent verification

Safe Rust

Complete cache disposability

These are proposed target capabilities, not existing implementation claims.

### PART LXXV — FINAL ARCHITECTURAL POSITION

### 103\. Cache within Vimbai

Applications

API services

Financial domains

Documents

Intelligence

Platform services

### Vimbai Cache

Universal performance acceleration infrastructure

Reuse · Validate · Accelerate · Invalidate · Evict · Recover

Request-local cache

Process memory

Persistent local cache

Shared distributed cache

Authoritative information

Ledger Core · Accounting · Database · Identity · Other domains

Supporting infrastructure

Runtime

Events

Access Control

Security

Offline Sync

Common

Admin

Integrations

Audit

### 104\. Definitive ownership

| Question                                            | Authoritative owner                               |
| --------------------------------------------------- | ------------------------------------------------- |
| Did the financial transaction commit?               | Ledger Core                                       |
| What is the correct financial balance?              | Ledger Core and applicable accounting projections |
| How is a statement calculated?                      | Accounting                                        |
| How is a mathematical result calculated?            | Calculations                                      |
| Where is authoritative information stored?          | Database                                          |
| Can previously retrieved information be reused?     | Cache                                             |
| Is the cached information sufficiently fresh?       | Cache using authoritative evidence                |
| Which cached entry should be evicted?               | Cache                                             |
| Which source changes invalidate cached information? | Authoritative owner and Cache contracts           |
| How are invalidation events distributed?            | Events                                            |
| Who can access the cached information?              | Security and Access Control                       |
| How much system memory is available?                | Runtime and resource infrastructure               |
| How should the allocated cache memory be used?      | Cache                                             |
| How are authoritative records synchronised?         | Offline Sync                                      |
| How are external cache services contacted?          | Appropriate adapters and Integrations             |
| Who independently verifies the system?              | Audit                                             |

### PART LXXVI — FINAL REPOSITORY ASSESSMENT

### 105\. Current verification status

| Requirement                                  | Status                      |
| -------------------------------------------- | --------------------------- |
| Actual Cache directory                       | Verified                    |
| Existing Cargo.toml                          | Inspected                   |
| Existing src/lib.rs                          | Inspected                   |
| Existing src/cache.rs                        | Inspected                   |
| Existing public operations                   | 5 confirmed                 |
| Existing persistent record kinds             | 2 confirmed                 |
| Existing unit tests                          | 5 confirmed                 |
| Existing eviction strategy                   | LRU confirmed               |
| Existing expiration                          | TTL confirmed               |
| Existing persistent backend                  | Graph-based store confirmed |
| Platform directory inventory                 | Inspected                   |
| Comprehensive target architecture            | Specified                   |
| Exhaustive cross-crate reconciliation        | Outstanding                 |
| Database concurrency capability verification | Outstanding                 |
| Repository governance reconciliation         | Outstanding                 |
| Independent per-file contracts               | Outstanding                 |
| Implementation                               | Not performed               |
| Compilation and testing                      | Not performed               |
| D4 readiness freeze                          | Outstanding                 |

### 106\. Final recommendation

Retain and expand the existing `vimbai_cache` crate.

The highest-priority improvement is replacing full-cache scans with indexed, scoped, concurrency-safe cache operations.

The next priorities are:

* Authoritative source revision tracking.

* Financial snapshot-aware freshness.

* Event-driven invalidation.

* Byte-weighted capacity management.

* Multi-tier caching.

* Single-flight loading.

* Tenant isolation and cache poisoning protection.

* Offline and distributed coherence.

* Resource adaptation and recovery.

I inspected the actual Cache crate at commit `79d03fb342158e32e6416d8192b3b923ea63e9a2`, including its manifest, source implementation and five existing unit tests. I also inspected the neighbouring Platform directory inventory.

The complete implementations of neighbouring crates, API consumers, database transaction capabilities and repository governance documents have not yet been exhaustively reconciled. The additional directories, cache strategies, backends and deployment profiles are proposed architectural decisions.

No repository files have been modified, no tests have been executed, and D4 readiness has not yet been established.

Ultimately, Vimbai Cache should accelerate the entire ecosystem, from a single offline mobile device to distributed organisations processing billions of operations, subject to verified infrastructure capacity.

Ledger Core preserves financial truth. Database preserves authoritative information. Accounting interprets financial information. Events distributes changes. Runtime manages resources. Cache accelerates access without compromising correctness.

Vimbai must be able to operate without its cache. With its cache, it should operate substantially more efficiently.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.


# Ownership

This file owns cache coherence and scoped derived views.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 42 source observation at 2187ba166dcc (blob 0cae8498f24e516e1e76ef8e912527480a4e1026): Cache has compiled expiry/LRU compatibility implementation.
Proposed protected behavior: Cache keys include rights and representation revisions. On revocation or unverifiable dependency, invalidate qualified reads before returning values.

Observed pinned source `rust/crates/platform/cache/src/cache.rs:240` (`let hits = whole(&counts, "hits") as f64;`): Cache totals currently convert stored hit and miss counts to floating values for a display ratio.

Reconciliation rule: Report exact measured hit and miss counts separately from a derived ratio and include a coverage indicator; zero observations are not a measured zero rate.

# Integration

```text
authorized source evidence and policy cut
   ↓
cache coherence and scoped derived views
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible datasets, rows or editions. Apply explicit work and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): A fixture with two hits and three misses reports exact counts 2 and 3, ratio 40 percent; no-read fixture reports 0 and 0 with ratio not measured.

Proposed acceptance IDs AR10, AR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

## Rev170: Cache file-level implementation readiness

The pinned map contains 1,018 Rust paths. This overlay adds the remaining 1,016 colocated contracts and preserves original source and design content. [Acceptance and compatibility](CACHE-ACCEPTANCE-170.md) documents the qualified boundary; new acceptance is NotRun. Legacy Cache source remains unchanged. No workflow changed.
