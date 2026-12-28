# Common failure, resilience and scalability qualification — Batch 55

Status: proposed design, not implemented. Evidence is inherited from pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3 inspections in Batches 50–54; no fresh repository retrieval in this batch. Original OVL/CO/DA/FC registers remain authoritative; exact mappings require review.

## FR-01 — Typed failures

Evidence/affected surface: `money.rs, document_money.rs, ledger.rs`.

Requirement: Distinguish absent, malformed, unsupported, overflow and unavailable evidence; preserve legacy adapters only at explicit compatibility boundaries.

Acceptance: Malformed JSON, missing party, invalid rate and valid zero produce distinct outcomes; no successful authoritative result for invalid input.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-02 — Checked arithmetic

Evidence/affected surface: `money.rs, dates.rs`.

Requirement: Use checked scale, exponent, division and date arithmetic; require explicit precision and rounding policy; reject unrepresentable requests before allocating.

Acceptance: Exercise zero divisor, extreme scale, exponent and i64 date bounds; no panic or fabricated zero.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-03 — Numerical qualification

Evidence/affected surface: `normal.rs, numbers.rs`.

Requirement: Validate model domains; return convergence status and error bounds; numerical policy is versioned, not an implicit posting rule.

Acceptance: Test NaN, infinity, zero volatility, expiry, tails and independent reference vectors.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-04 — Resource budgets

Evidence/affected surface: `hash.rs, money.rs, ledger.rs`.

Requirement: Accept caller-provided work and memory budgets; stream digests, bound decimal expansion and aggregate with indexed lookup preserving first-seen order.

Acceptance: Budget exhaustion returns typed failure; chunked digest equals historical digest; aggregation matches valid legacy vectors.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-05 — Concurrency

Evidence/affected surface: `ids.rs, clock.rs`.

Requirement: Immutable reference snapshots and explicit execution context; no global mutable financial policy; delegate distributed identity authority to platform.

Acceptance: Parallel calculations match serial results; concurrent snapshot replacement cannot mix versions.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-06 — Cancellation

Evidence/affected surface: `proposed shared execution context`.

Requirement: Cooperative checkpoints in long calculations; return cancellation without publishing partial results; runtime owns scheduling.

Acceptance: Cancel at each checkpoint; retry same immutable input produces same completed result.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-07 — Offline reference integrity

Evidence/affected surface: `iso_currencies.rs, fx.rs`.

Requirement: Pin reference versions and provenance; missing required data is an explicit failure; sync and persistence remain external.

Acceptance: Offline replay with same snapshot matches online; missing snapshot never silently uses latest.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-08 — Failure propagation

Evidence/affected surface: `lib.rs, document_money.rs`.

Requirement: Stable error codes and safe structured context; adapters map errors without losing cause; never log secrets or raw private financial payloads.

Acceptance: Round-trip errors across wire and runtime; redact sensitive values; unknown error code remains failure.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-09 — Recovery and isolation

Evidence/affected surface: `ledger.rs, hash.rs`.

Requirement: Pure functions have no commit authority; discard incomplete outputs; ledger and runtime own durable recovery and retry policy.

Acceptance: Injected failures leave authoritative state unchanged in consumer integration tests.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## FR-10 — Scalability evidence

Evidence/affected surface: `ledger.rs, hash.rs, money.rs`.

Requirement: Benchmark work, allocation and latency across configurable input sizes; publish hardware and policy; no universal throughput claims.

Acceptance: Measure increasing distinct parties and payload sizes; demonstrate expected complexity and controlled budget failure.

Failure disposition: fail explicitly, preserve input evidence and prevent authoritative publication; consumer owns transaction rollback. Status: design only.

## Ownership and migration

Common owns pure typed primitives and immutable evaluation context; Runtime owns scheduling, cancellation delivery and resource admission; adapters own transport and storage; Ledger Core owns authoritative posting and replay. Introduce checked APIs alongside legacy APIs, inventory callers, migrate authoritative paths first, compare golden vectors, then retire compatibility only after consumer approval. Roll back API routing, never rewrite historical records.

## Release gate

Require unit, property, fuzz, concurrency, offline replay and consumer integration evidence, measured resource profiles, and reviewed OVL mappings. No D4 promotion from design coverage.


## Batch 69 scalability reconciliation

Resource exhaustion and cancellation must preserve previous verified state and reject incomplete partition sets. See SP-08–10.


## Batch 71 — Operational diagnostics
Inject unavailable diagnostic sinks and malformed rate inputs; distinguish absent, invalid and unavailable. Required audit evidence is enforced by the authoritative caller. See `OBSERVABILITY-DIAGNOSTICS-QUALIFICATION.md`.
