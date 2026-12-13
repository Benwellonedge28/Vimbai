# Testing, verification and conformance qualification — Batch 57

Status: proposed; no tests executed. Extends PC-01–09 rather than creating a competing harness. Evidence basis: pinned source excerpts from Batches 50–54, commit a8b5ac33941a5a008718c45c6771f0d78de503d3.

## TV-01 — Unit

Scope: money.rs, dates.rs, currencies.rs.

Acceptance: Exact decimal parsing, invalid Gregorian dates, unknown currency; assert typed rejection and unchanged valid legacy outputs.

Evidence: Independent decimal and calendar fixtures. Required cases that fail, are skipped or lack evidence block qualification.

## TV-02 — Integration

Scope: wire, treasury_fx, accounting, ledger-services.

Acceptance: Round-trip decimal strings through wire and consumer boundaries; compare currency, scale and value; do not write ledger state from Common tests.

Evidence: Consumer-owned fixtures and interface version. Required cases that fail, are skipped or lack evidence block qualification.

## TV-03 — Property

Scope: Money allocation and aggregation.

Acceptance: Generate signed amounts and valid weights; allocation sum equals original quantized total; check exact addition associativity only before rounding.

Evidence: Seed, generator edition and minimized counterexample. Required cases that fail, are skipped or lack evidence block qualification.

## TV-04 — Differential

Scope: normal.rs, hash.rs, fx.rs.

Acceptance: Compare digest bytes with independent SHA-256; compare CDF and option values against high-precision oracle with absolute and relative tolerances specified by model.

Evidence: Oracle version and independent review. Required cases that fail, are skipped or lack evidence block qualification.

## TV-05 — Fuzz

Scope: document_money.rs, dates.rs, money.rs.

Acceptance: Exercise malformed JSON, huge exponents, invalid UTF-8 at decoding boundary and nonfinite numbers; require typed failure within admitted budget, no silent zero.

Evidence: Corpus digest and crash reproducer. Required cases that fail, are skipped or lack evidence block qualification.

## TV-06 — Numerical

Scope: normal.rs and financial math.

Acceptance: Check zero maturity, zero volatility, invalid spot, deep tails and put-call parity within certified intervals; distinguish unsupported model from non-convergence.

Evidence: Precision, error metric and model edition. Required cases that fail, are skipped or lack evidence block qualification.

## TV-07 — Concurrency

Scope: ids.rs, immutable reference snapshots.

Acceptance: Run simultaneous generation across processes and restarts; check collisions and stable aggregation order; do not infer global uniqueness from finite tests.

Evidence: Schedule, process count and identifier scheme. Required cases that fail, are skipped or lack evidence block qualification.

## TV-08 — Historical replay

Scope: fx.rs, iso_currencies.rs, dates.rs.

Acceptance: Pin historical rate and catalogue editions; replay without network or wall clock; missing edition fails rather than substituting current data.

Evidence: Snapshot digest and effective date. Required cases that fail, are skipped or lack evidence block qualification.

## TV-09 — Cross-platform

Scope: Common public interfaces.

Acceptance: Run same vectors on supported desktop/mobile targets; exact outputs and canonical bytes match; approximate outputs satisfy declared intervals.

Evidence: Target, compiler, lockfile and features. Required cases that fail, are skipped or lack evidence block qualification.

## TV-10 — Resource

Scope: hash.rs, ledger.rs, decimal parsing.

Acceptance: Measure streaming hash and indexed aggregation across configured sizes; test cancellation and admission refusal; no completed result on interruption.

Evidence: Peak memory, elapsed time, input shape and policy. Required cases that fail, are skipped or lack evidence block qualification.

## TV-11 — Migration

Scope: legacy Common facades and consumers.

Acceptance: Compare old/new valid fixtures; intentional corrections require approved semantic version and migration note; historical commitments remain untouched.

Evidence: Compatibility matrix and rollback rehearsal. Required cases that fail, are skipped or lack evidence block qualification.

## TV-12 — Independent verification

Scope: all Common foundations.

Acceptance: Reviewer independently reproduces build and vector results, checks missing/skipped cases and records unresolved failures; no D4 on documentation alone.

Evidence: Signed or authenticated review record and artifact digests. Required cases that fail, are skipped or lack evidence block qualification.

## Execution and ownership

Use existing portable conformance vector envelope and case IDs. Root harness tests primitives; specialists own model-specific vectors; consumer packages own integration tests; Ledger Core owns authoritative commitment and replay tests. Runtime owns resource admission. Register each case once and link it to relevant FC and OVL identifiers after individual review. Preserve original fixture bytes. Run unit and negative cases before integration, then cross-target and migration checks, then independent review. Record pass, fail, unsupported and not-run separately; do not rewrite expected values to hide regressions. Rollback retains previous qualified facade and reference editions. No implementation or D4 promotion authorized.


## Batch 69 scalability reconciliation

Benchmark geometric workloads with independent correctness oracles and raw reproducible measurements. See SP-11–12.


## Batch 74 — build and release qualification

BR-12 requires independent command replay with toolchain, target, feature, lockfile digest and exit status evidence. See assurance/BUILD-RELEASE-QUALIFICATION.md.
