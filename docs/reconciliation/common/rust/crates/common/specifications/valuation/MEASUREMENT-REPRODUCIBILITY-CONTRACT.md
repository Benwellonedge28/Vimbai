# Measurement Reproducibility Contract

Batch 46 — proposed normative design; not implemented or D4-qualified.

## Evidence and scope
Repository `Benwellonedge28/Vimbai`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, original `rust/crates/common/valuation/VALUATION-DESIGN.md`, blob `3b1e0352940bf0e44552fb998ffdd1cf564eca36`. Opening sections inspected; complete semantic comparison pending. This extends `MEASUREMENT-MODELS.md` without replacing its requirements or renumbering the original registers.

## Interface and authority
Measurement request binds purpose, method edition, subject, effective date, knowledge cutoff, observation IDs, currency and assumptions. Resolve observations through Market Data; delegate discount factors to Financial Mathematics and probability estimates to Statistics or Actuarial. Return value interval, method, exclusions and evidence. Do not select accounting recognition policy.

## Execution and failure semantics
Use Safe Rust and explicit caller-supplied resource and precision contexts. Canonical input evidence must include algorithm edition and dependency editions. Reject incompatible units and currencies unless explicit conversion evidence is supplied. Distinguish missing input, invalid input, unsupported method, nonconvergence, cancellation and exhausted resources. Never convert failure into zero. Persist no authoritative financial records; orchestration and storage remain external. Historical replay must not consult mutable latest data.

## Acceptance obligations
A cash flow of 100 with certified factor [0.79,0.81] yields [79,81]; do not publish a unique rounded amount when endpoints round differently. Revised quotes must not change a replay with pinned observations. Missing comparable evidence returns unresolved.

Test cancellation, resource exhaustion, invalid evidence, numerical ambiguity and deterministic replay. Qualification requires independent reference vectors, cross-platform tests and recorded evidence; these tests are specified, not executed.
