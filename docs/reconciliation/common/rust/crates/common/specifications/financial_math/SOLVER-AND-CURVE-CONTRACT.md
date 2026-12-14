# Solver And Curve Contract

Batch 46 — proposed normative design; not implemented or D4-qualified.

## Evidence and scope
Repository `Benwellonedge28/Vimbai`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, original `rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`, blob `aaf25aab10e376d01c374a42d373fae98a836e86`. Opening sections inspected; complete semantic comparison pending. This extends `FINANCIAL-MODELS.md` without replacing its requirements or renumbering the original registers.

## Interface and authority
Accept ordered dated cash flows, rate convention, calendar edition, curve knots and requested precision. Delegate generic root isolation and bounded approximation to Common numerical primitives. Return certified root intervals, residual bounds and search coverage; distinguish no root from incomplete search. Extrapolation requires explicit policy.

## Execution and failure semantics
Use Safe Rust and explicit caller-supplied resource and precision contexts. Canonical input evidence must include algorithm edition and dependency editions. Reject incompatible units and currencies unless explicit conversion evidence is supplied. Distinguish missing input, invalid input, unsupported method, nonconvergence, cancellation and exhausted resources. Never convert failure into zero. Persist no authoritative financial records; orchestration and storage remain external. Historical replay must not consult mutable latest data.

## Acceptance obligations
Flows -100,230,-132 at equal periods have yields 0.1 and 0.2; return both in a search covering both. Reject duplicate knots and missing rate conventions. Exact knots reproduce their values. Budget exhaustion returns incomplete, never a guessed yield.

Test cancellation, resource exhaustion, invalid evidence, numerical ambiguity and deterministic replay. Qualification requires independent reference vectors, cross-platform tests and recorded evidence; these tests are specified, not executed.


## Batch 106 — Financial mathematical interfaces

FC-310–325 refined in `assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md` (Common-relative). 136 exact rational reference checks passed; no Rust tests. Explicit signed cash flows, zero-rate handling, multiple-root search coverage and typed failure required. No dependency or readiness promotion.
