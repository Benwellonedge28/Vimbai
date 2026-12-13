# Concurrency and distributed correctness qualification — Batch 70

Status: proposed design; no implementation or executable evidence. Scope: Common root and specialist foundations. Runtime owns scheduling, distributed execution and cancellation delivery; Storage owns durable atomic publication; Ledger Core owns authoritative recording, replay and transaction consistency. Common must not introduce a competing consensus, transaction or scheduling engine.

## Repository evidence
Fresh retrieval at pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3` (not a claim about current HEAD):

- `rust/crates/common/src/ids.rs`, blob `15163aa4bfbf170f18c5845733a2be5b1c3f4512`: relaxed AtomicU64 counter is atomic within one process, not globally unique; clock XOR and overwritten UUID markers are not an injective distributed identity scheme. Existing shape test does not prove uniqueness.
- `rust/crates/common/src/clock.rs`, blob `7d656493ea94c194df5e14d12ef5bfac27a9383e`: SystemTime seconds as f64, epoch fallback on failure; test assumes wall clock cannot regress. Separate elapsed time from event time.
- `rust/crates/common/src/fx.rs`, blob `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`: RateTable owns Vec<Rate>, read methods borrow immutable rows, no atomic publication mechanism in this file. max_by on date alone selects last equal maximum; in_force does not filter source or publication cutoff. dated checks shape only. Translated::balances subtracts its own residual and is tautological, not independent verification. Source excerpt includes implementation and most tests; no full consumer inspection.

## Contracts

### CD-01 — Deterministic parallelism

Design: Pin inputs, policy and reference edition; exact reductions may partition freely only if associative; approximate reductions require fixed merge tree.

Acceptance: Permute worker counts and completion order; compare canonical outputs.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-02 — Thread safety

Design: Expose immutable shared values; mutable builders remain task-local; require Send/Sync only where actually needed.

Acceptance: Compile trait assertions and stress shared reads; no unsafe workaround.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-03 — Snapshot consistency

Design: Acquire one immutable edition handle per operation; never re-read active pointer during calculation.

Acceptance: Activate B while A readers run; each result uses exclusively A or B.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-04 — Atomic activation

Design: Storage/runtime own durable compare-and-swap publication; Common validates complete edition and dependency closure.

Acceptance: Competing writers and crash before/after commit preserve one complete active edition.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-05 — Partitioned computation

Design: Use stable partition identities and disjoint input coverage; exact merge state carries counts and digest; no per-partition rounding.

Acceptance: Duplicate or missing partition fails; partitioned sum equals serial sum.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-06 — Distributed identity

Design: Existing service_id is compatibility only; inject qualified identity provider; persist namespace and uniqueness evidence at owner boundary.

Acceptance: Simulate restart, clock rollback and identical node clocks; reject duplicate identity at authoritative store.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-07 — Time semantics

Design: Separate wall clock, monotonic elapsed time and logical ordering; fallible clock never substitutes epoch on failure.

Acceptance: Inject backward clock and pre-epoch reading; deadlines use monotonic clock and replay uses captured time.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-08 — Rate selection

Design: Require validated date, source authority, publication cutoff and explicit revision precedence; reject unresolved ties.

Acceptance: Permute same-date conflicting rows; identical selected revision or typed ambiguity.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-09 — Failure isolation

Design: Return typed partition failure; never publish partial financial result as complete; runtime owns retry and transport.

Acceptance: Lose one worker; result remains incomplete until verified retry succeeds.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-10 — Cancellation and recovery

Design: Cooperative budget checks; checkpoint only canonical intermediate state bound to input and algorithm version.

Acceptance: Cancel at each checkpoint; resume with matching snapshot or reject mismatch.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-11 — Independent consistency

Design: Compare independently supplied expected balances, adjustment and evidence; computed residual alone is not proof.

Acceptance: Supply incorrect expected adjustment; verification must fail.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

### CD-12 — Qualification

Design: Record target, feature set, worker count, partition plan, seed, input digest and output digest; separate design from executed evidence.

Acceptance: Run serial/parallel differential suite and fault injection on supported targets before D4.

Failure disposition: return explicit typed failure or incomplete evidence; preserve prior verified state; no silent fallback.

## Proposed interface boundaries
SnapshotHandle binds edition identity, digest and immutable reference view. ComputationContext binds captured time, policy, algorithm version and budget; it contains no scheduler or database. PartitionResult binds partition identity, input coverage and merge state. These are semantic proposals, not verified exports; reconcile with existing FC paths before adding files. Runtime supplies cancellation and resource admission through narrow interfaces. No global mutable reference catalogue in Common.

## Specialist qualification matrix
- **currency:** pin denomination and rate edition; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **financial_instruments:** partition cash flows without duplicate settlement; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **units:** pin conversion graph; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **commodities:** pin grade and measurement definitions; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **jurisdiction:** pin authority and applicability edition; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **calendar:** pin timezone and holiday edition; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **classification:** pin graph and crosswalk; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **standards:** pin adoption and edition; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **market_data:** deduplicate observations by authoritative revision; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **valuation:** stable scenario identifiers and merge; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **financial_math:** fixed solver policy and convergence evidence; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **actuarial:** disjoint cohorts and reproducible scenario seeds; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **economic_events:** stable occurrence identities; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **contracts:** disjoint obligation schedules; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **statistics:** stable merge tree and error bounds; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.
- **internationalisation:** pin locale and formatting edition; qualify concurrent snapshot changes and serial/parallel equivalence where applicable.

## Migration and release
Preserve existing APIs as explicitly legacy until consumers migrate. Inventory callers of service_id, moment, RateTable and balances; add regression tests before changing semantics. Do not treat rate selection as posting authorization. No new FC identifiers or graph edges admitted. D4 blocked pending actual imports, compilation, concurrency and fault-injection evidence.


## Batch 176 — G6 operational assurance

See `common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md`. Ten existing contracts qualified for proposed Rust acceptance; fresh pinned hash.rs confirms full input copying and unchecked bit length. Reuse FC-102 and RFM-01–08. No execution, dependency admission or gate closure.
