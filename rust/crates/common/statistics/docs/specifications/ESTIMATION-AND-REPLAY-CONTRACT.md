# Estimation And Replay Contract

Batch 46 — proposed normative design; not implemented or D4-qualified.

## Evidence and scope
Repository `Benwellonedge28/Vimbai`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, original `rust/crates/common/statistics/STATISTICS-DESIGN.md`, blob `d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3`. Opening sections inspected; complete semantic comparison pending. This extends `STATISTICAL-MODELS.md` without replacing its requirements or renumbering the original registers.

## Interface and authority
Accept versioned observations, unit, missingness policy, estimator edition, weights, seed and stream mapping where applicable. Return estimate, uncertainty type, effective sample size and diagnostics. Partition-independent simulation uses stable draw indices; reduction uses declared canonical ordering or exact accumulators.

## Execution and failure semantics
Use Safe Rust and explicit caller-supplied resource and precision contexts. Canonical input evidence must include algorithm edition and dependency editions. Reject incompatible units and currencies unless explicit conversion evidence is supplied. Distinguish missing input, invalid input, unsupported method, nonconvergence, cancellation and exhausted resources. Never convert failure into zero. Persist no authoritative financial records; orchestration and storage remain external. Historical replay must not consult mutable latest data.

## Acceptance obligations
For observations 1 and 3, mean 2 and population variance 1. Reject negative weights, zero total weight and singular regression without a declared remedy. Replay identical draw indices across partitions. Reject observations recorded after training cutoff.

Test cancellation, resource exhaustion, invalid evidence, numerical ambiguity and deterministic replay. Qualification requires independent reference vectors, cross-platform tests and recorded evidence; these tests are specified, not executed.
