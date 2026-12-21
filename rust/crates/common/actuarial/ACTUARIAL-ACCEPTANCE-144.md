# Ownership

This file owns acceptance for 733 planned Actuarial targets at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. None of the proposed runtime cases below have run.

# Does not own

This file does not own insurer decisions, individual health assessments, accounting recognition, payments or release approval.

# Invariants

At the pin, [Group Accounting pension](../../calculations/group_accounting/src/pension.rs) explicitly preserves the zero-actual-return substitution quirk. Keep that response at the legacy boundary while requiring exact typed observed zero versus missing for new qualification. [Common Money](../src/money.rs) remains the monetary owner. Actuarial is design-only at this pin.

# Integration

```text
Pinned source facts and scope-controlled fixtures
   ↓
Actuarial independent acceptance
   ↓
implementation and verification gates
```

Sequence: aggregate/approved assumptions; qualified benefit and claims arithmetic; actuarial scenarios and execution evidence; immutable history and regression. No phase takes over financial or operational ownership.

# Scalability

No semantic limit is imposed on legitimate record counts or quantities. Measure page sizes and workload throughput separately from business semantics.

# Determinism

Use pinned registered editions, both temporal cutoffs, qualified owner inputs and exact contractual arithmetic. Measure full identity and reference parity, not totals.

# Resource safety

Use isolated fixtures, safe Rust and approved data. Do not simulate passing production gates from baseline results.

# Errors

Distinguish NotRun, Blocked, Failed and Passed; documentation validation is not runtime readiness.

# Serialization

Fixtures retain scope, stable IDs, exact units/currency, precision, evidence and qualified independent outcomes.

# Testing

## Handoff qualification

D144-A: qualify assumptions at exact scope and date, keep uncovered observations explicit, and do not normalize incomplete cohorts by default.

Pinned owner: `rust/crates/common/actuarial/ACTUARIAL-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D144-A

**Qualified aggregate assumptions and scope (NotRun).** Two externally approved synthetic exposure cohorts use identical display labels but distinct scope IDs and valuation dates. An assumption approved for one cannot qualify the other. Weighted aggregation retains the uncovered portion explicitly, never assigning a missing driver zero or normalizing by default. A user profile does not create actuarial approval, entitlement or access.

## D144-B

**Aggregate table and contingent probability coverage (NotRun).** For an approved synthetic actuarial model, one financial-state row has 0.7 remaining, 0.2 qualifying departure and 0.1 in another eligible state. Preserve exact row mass 1.0; replace 0.1 with missing to produce an incomplete rather than normalized row. Use approved aggregate actuarial table semantics only; do not infer individual or biological outcomes.

## D144-C

**Coverage and contingent timing (NotRun).** A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited.

## D144-D

**Claims triangle and exact conservation (NotRun).** With old cohort eligible cumulative reported values USD100 then USD125, a qualified link ratio is 1.25 for that cohort. A newer origin lacks an observed development cell; do not use zero or claim it has matured. Split a compatible synthetic USD100 modelled loss into USD30 ceded and USD70 retained under approved assumptions. This says nothing about whether USD30 was accepted or received.

## D144-E

**Pension legacy and projection (NotRun).** Preserve the existing Group Accounting calculator's legacy interpretation of reported zero actual return by substituting expected return at that boundary only. In the new qualified input, actual USD0 remains observed zero, with missing separately unqualified. A synthetic projected plan asset USD80 and obligation USD100 may give funding ratio 0.8 only when basis and date agree; ratio is not a compliance finding or posted deficit.

## D144-F

**Financial scenario and model governance (NotRun).** With an approved USD100 baseline and externally supplied synthetic insurance stress of USD15, expose USD115 as modelled scenario, not observed experience or policy approval. Changing cohort scope or missing approval must prevent reliance even if amounts agree. For population, medical and catastrophe topics only qualified aggregate administrative/financial values are used, without mechanism, clinical advice or individual decision.

## D144-G

**Execution and result provenance (NotRun).** Run two seeded financial-only aggregate projection partitions with exact disjoint cohorts and compare serialized outputs with serial reference. Interrupt one run at a checkpoint; do not infer complete coverage. Resume exact version/seed or return NotReproducible. An execution receipt is a calculation result, never Accounting recognition, underwriting or a paid benefit.

## D144-H

**Historical registry and compatibility (NotRun).** Stage a table with equal row counts and sums but one mismatched age band/exposure basis; fail semantic activation. Preserve original applicable dataset, assumptions and version for historic runs even after an approved revision. Suppress unauthorized fields on export; results remain qualified only for explicit allowed aggregate use. Baseline application tests are not certification of Actuarial runtime.
