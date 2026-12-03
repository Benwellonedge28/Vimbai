# clock.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `7d656493ea94c194df5e14d12ef5bfac27a9383e`. Complete source inspected. D2 candidate; proposed interfaces, unclaimed local draft.

## Authority and observed behavior
moment returns wall-clock seconds as f64, maps pre-epoch/error to zero. Test assumes 2020–2100 and consecutive wall-clock monotonicity, neither a durable contract. Request-provided time is not trusted security time.

## Proposed contract
`Clock` provider exposes `wall_now() -> Result<WallReading, ClockError>` and `monotonic_now() -> Result<MonotonicTick, ClockError>`; wall reading carries checked signed integer epoch representation, uncertainty, source and trust status; monotonic tick bound to process/boot identity and used only for elapsed duration. Explicit `BusinessDate` supplied by caller remains distinct from trusted event time. Persisted transaction order comes from storage sequence, never wall time. Security authority defines acceptable uncertainty, expiry and rollback policy; no independent identity clock policy here. Inject provider into services, use fixed deterministic test clock. Convert SystemTime before/after epoch with checked signed arithmetic; do not map error to zero. Detect rollback against trusted persisted watermark where policy requires, return degraded trust and refuse sensitive operations when uncertainty exceeds policy. Offline trusted local provider supported; no compulsory remote time service. Restore epoch prevents replay of old authorization state; storage owns durable watermark.

## Integration and migration
Reconcile platform identity clock and database columns now_seq with common types; retain legacy moment only for nonsecurity display until consumers migrated. Time serialization versioned, exact integers or canonical timestamp string; no floating-point ordering. No hardcoded calendar year validity range. Safe Rust, no panics, no global mutable test clock. Health reports uncertainty and unavailable status, not fabricated timestamp.

## Acceptance criteria
1. Pre-epoch time represented or explicitly rejected, never zero fallback.
2. Clock rollback detected under security policy.
3. Monotonic ticks cannot be compared across boot identities.
4. Elapsed duration independent of wall-clock adjustment.
5. Deterministic test clock supports replay.
6. Untrusted request time cannot authorize expiry.
7. Concurrent events ordered by storage sequence.
8. Offline uncertainty and unavailable clock produce explicit outcomes.
