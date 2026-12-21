# Ownership

This file owns acceptance for 519 planned Financial Math targets at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. None of the proposed runtime cases below have run.

# Does not own

This file does not own investment advice, approval, Accounting recognition, Ledger posting, financial transaction execution, or real-world outcomes.

# Invariants

At the pin, [Treasury debt management](../../domains/treasury/src/debt_management.rs) documents monthly calculation, zero-rate branch and output rounding. Preserve existing adapter behavior, while new consumers state original frequency, timing and precision explicitly. [Common Money](../src/money.rs) owns exact monetary semantics. Financial Math remains design-only at this pin.

# Integration

```text
Pinned source facts and scope-controlled fixtures
   ↓
Financial Math independent acceptance
   ↓
implementation and verification gates
```

Sequence: exact values and conventions; numeric results and reconciliation; scoped financial solvers and execution evidence; compatibility and regression. No phase takes over financial or operational ownership.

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

D143-C: USD33.33, USD33.33 and USD33.34 require approved final-adjustment policy, and do not constitute payment.

Pinned owner: `rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D143-A

**Exact operands and time conventions (NotRun).** 100 basis points encode exactly as fraction 1/100. Distinguish a missing rate from explicit zero and distinguish Common Money USD10 from ZWG10. Exact date comparison uses pinned Calendar basis: absent day-count convention cannot silently become a month or a 365-day year. Unsupported intermediate precision returns typed PrecisionUnsupported and never publishes a rounded result as exact.

## D143-B

**Zero-rate and discounted value (NotRun).** A qualified zero-rate scenario divides USD100 across four equal end-of-period principal amounts of USD25. First-period interest is USD0, not missing. With an eligible -USD100 flow at zero followed by +USD110 one period later at explicitly approved 10% per period, net present value is exactly USD0 under the chosen exact-period fixture. Remove the rate and expect missing input, not zero result.

## D143-C

**Amortisation, residual and payment timing (NotRun).** For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted.

## D143-D

**Compatible valuation scenarios and forecasts (NotRun).** A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals.

## D143-E

**Allocation and rounding conservation (NotRun).** Distribute USD100.00 by explicit equal weights over IDs A, B and C at cent precision. With chosen largest remainder and stable A-first tie-break, outputs USD33.34, USD33.33 and USD33.33 sum to exactly USD100.00. Changing input order cannot change tie result. Keep no-coverage weights typed missing and no silent equal allocation for unsupported drivers.

## D143-F

**Root ambiguity, bounds and reproducibility (NotRun).** For the financial periodic cashflow series -USD100, +USD230, -USD132, both 10% and 20% are valid IRR candidates on a declared [0%,30%] financial rate domain. Return both or explicit ambiguity under approved precision, not silently the first. Re-evaluate original residual for every qualified candidate. Force an insufficient execution budget and report incomplete/exhausted, not no root. Replay version-pinned requests with the same method/policy.

## D143-G

**Legacy compatibility and independently measured performance (NotRun).** Retain Treasury's existing monthly conventional basis and decimal/API behaviors. Qualified generalized schedules require stated frequency and source coverage rather than monthly default. Verify exact serialization and typed undefined versus zero, and compare deterministic concurrent and streamed results with isolated reference fixtures before measuring execution costs. An unrun scenario receives NotRun.
