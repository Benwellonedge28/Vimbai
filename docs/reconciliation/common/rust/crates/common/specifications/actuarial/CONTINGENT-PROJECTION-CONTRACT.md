# Contingent Projection Contract

Batch 46 — proposed normative design; not implemented or D4-qualified.

## Evidence and scope
Repository `Benwellonedge28/Vimbai`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, original `rust/crates/common/actuarial/ACTUARIAL-DESIGN.md`, blob `123943ac36d3c75931b5ebe23c74d00effa22137`. Opening sections inspected; complete semantic comparison pending. This extends `LIFE-CONTINGENT-MODELS.md` without replacing its requirements or renumbering the original registers.

## Interface and authority
Accept versioned mortality and transition assumptions, initial state distribution, benefit schedule, timing, discount basis and projection horizon. Delegate general estimation to Statistics and discounting to Financial Mathematics. Return state probabilities, expected benefits and certified error bounds, not reserves approved for accounting.

## Execution and failure semantics
Use Safe Rust and explicit caller-supplied resource and precision contexts. Canonical input evidence must include algorithm edition and dependency editions. Reject incompatible units and currencies unless explicit conversion evidence is supplied. Distinguish missing input, invalid input, unsupported method, nonconvergence, cancellation and exhausted resources. Never convert failure into zero. Persist no authoritative financial records; orchestration and storage remain external. Historical replay must not consult mutable latest data.

## Acceptance obligations
Conditional mortality 0.1 then 0.2 yields survival 0.72. A benefit of 100 payable on survival with factor 0.9 has expected present value 64.8. Reject transition rows not summing to one, missing ages and unsupported extrapolation. Absorbing death state remains absorbing.

Test cancellation, resource exhaustion, invalid evidence, numerical ambiguity and deterministic replay. Qualification requires independent reference vectors, cross-platform tests and recorded evidence; these tests are specified, not executed.
