# Scalability, performance and resource qualification — Batch 69

Status: proposed design; no executable measurements. Scope: Common root and all 16 specialist foundations. Source observations reuse pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3 from earlier inspections.

## SP-01 — Arbitrary precision

Evidence/boundary: Money::pow and pow10 grow coefficients; Money::over has fixed decimal scale.

Required design: Estimate coefficient digits and scale with checked arithmetic before work; admit against caller budget; preserve exact results or return typed exhaustion.

Acceptance: Sweep coefficient sizes and exponents; compare admitted outputs with independent integer/rational oracle; rejected requests must not return zero.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-02 — Memory efficiency

Evidence/boundary: hash::sha256_hex copies the input into a padded Vec.

Required design: Use incremental digest state with bounded block buffering; retain existing digest bytes; account for output and scratch allocations separately.

Acceptance: Compare chunked and one-shot digests at 55,56,63,64,65 bytes and large streamed inputs; measure peak memory.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-03 — Streaming

Evidence/boundary: ledger::replayed_balances uses JSON and repeated linear searches; not authoritative replay.

Required design: Provide typed incremental generic aggregation only; adapters decode and Ledger Core owns authoritative replay. Use bounded chunks and explicit end-of-stream validation.

Acceptance: Partition identical inputs at every boundary; compare exact results; truncated stream must fail without claiming completeness.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-04 — Parallel execution

Evidence/boundary: Existing ids use a process-local atomic counter; not a distributed identity guarantee.

Required design: Keep pure operations reentrant; immutable snapshots shared by reference; Runtime owns worker pools. Do not use scheduling order as a tie-breaker.

Acceptance: Run identical workloads under varied worker counts and schedules; verify output and error ordering.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-05 — Deterministic aggregation

Evidence/boundary: Money::sum folds exact decimals; approximate statistical reductions can be order dependent.

Required design: Exact associative reductions may merge partitions; approximate reductions require pinned merge tree and error contract; canonical stable tie keys.

Acceptance: Permute exact inputs and partitions; verify conservation; compare approximate outputs against declared tolerance and pinned topology.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-06 — Large catalogues

Evidence/boundary: iso_currencies is a static table; historical editions need explicit identity.

Required design: Index immutable editions by canonical key and validity interval; paginate with edition-bound cursor; avoid full catalogue clones.

Acceptance: Test lookup and iteration at geometric catalogue sizes; activation during traversal must not mix editions.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-07 — Mobile operation

Evidence/boundary: Resource budgets must reflect device capacity, not business size.

Required design: Support small working sets, lazy reference access and explicit offline missing-data errors; no mandatory network calls in pure computations.

Acceptance: Run offline with constrained memory; compare admitted outputs to desktop vectors; report unavailable reference editions.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-08 — Distributed compatibility

Evidence/boundary: Common is not a distributed scheduler or consensus engine.

Required design: Define versioned partition descriptors and merge contracts for eligible operations; include input digest, policy and reference edition; Runtime handles transport and retry.

Acceptance: Duplicate, omit and reorder partitions; reject incomplete or mismatched sets; merge only compatible results.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-09 — Resource budgets

Evidence/boundary: Money::to_fixed and parse can request large output or coefficient storage.

Required design: Caller supplies limits for bytes, digits, scale, operations and output; checked estimates before allocation; distinguish policy denial from arithmetic invalidity.

Acceptance: Exercise each limit independently and boundary plus one; no silent rounding or truncation.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-10 — Cancellation

Evidence/boundary: Long-running exact allocation and numerical solvers require bounded progress.

Required design: Cooperative checkpoints at bounded work intervals; no partial success; resumable state only for explicitly versioned algorithms with input and policy digests.

Acceptance: Cancel at each checkpoint; resume under identical context; reject changed input or algorithm version.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-11 — Regression testing

Evidence/boundary: Existing unit tests do not establish throughput or memory ceilings.

Required design: Record target, compiler, features, dataset digest, warmup, sample distribution and peak memory; compare against approved target-specific baselines.

Acceptance: Benchmark geometric input sizes and adversarial distributions; report median and tail latency, allocations and throughput; no invented universal thresholds.

Failure: typed error with operation and budget category; no partial authoritative result.

## SP-12 — Independent qualification

Evidence/boundary: Design contracts are not measured performance evidence.

Required design: Require reproducible harness, raw measurements, independent correctness oracle and review; gate releases on approved workload envelopes.

Acceptance: Reproduce on mobile and server targets; retain failed runs; no D4 promotion without actual evidence.

Failure: typed error with operation and budget category; no partial authoritative result.

## Specialist workload matrix

| Foundation | Workload | Qualification |
|---|---|---|
| currency | dated rate and denomination lookup | edition-pinned indexed lookup |
| units | conversion graph | bounded traversal and exact rational conversion |
| commodities | catalogue and quantities | paged immutable edition |
| jurisdiction | authority intervals | indexed applicability |
| calendar | date ranges | lazy iteration |
| classification | crosswalk graph | bounded graph traversal |
| standards | edition selection | historical index |
| market_data | observation streams | ordered incremental selection |
| valuation | scenario batches | pinned model and merge policy |
| financial_math | solver iterations | convergence and cancellation |
| actuarial | cohort projections | partitioned exact or bounded-error results |
| economic_events | occurrence streams | stable ordering and evidence |
| contracts | obligation schedules | lazy generation |
| financial_instruments | cashflow schedules | bounded streaming |
| statistics | large samples | stable reduction and error bounds |
| internationalisation | formatting batches | bounded output without semantic change |

## Admission and release

Common owns computational cost contracts and pure algorithms; Runtime owns scheduling and admission; Storage owns persistence; Ledger Core owns authoritative replay. No new FC IDs or dependency edges are admitted. Benchmark thresholds must be approved per deployment profile. Existing compatibility paths remain until consumer migration is verified.


## Batch 70 — concurrency reconciliation

Parallel speedup is admissible only after CD-01/CD-05 serial equivalence, disjoint coverage and deterministic merge qualification.

See `assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` for acceptance and evidence.
