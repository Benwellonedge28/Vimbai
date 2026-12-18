# Half-even display conversion

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [CALCULATIONS-DESIGN.md](../../../rust/crates/calculations/CALCULATIONS-DESIGN.md) · [TREASURY-DESIGN.md](../../../rust/crates/domains/treasury/TREASURY-DESIGN.md)

**Typed input / prestate:** ExactRational Scale2 RoundingConsent

**Decision / exact output:** USD1.005→1.00 and USD1.015→1.02

**Qualification and no-effect condition:** Undefined mode does not use platform default

**Legacy compatibility:** Keep Treasury cash-management liquidity calculations unchanged; use explicit exact calculation with pinned inputs on the opt-in forecast surface.

## Acceptance cases

### B078-calc-half-even-display-conversion-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-calc-half-even-display-conversion-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-calc-half-even-display-conversion-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-calc-half-even-display-conversion-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-calc-half-even-display-conversion-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-calc-half-even-display-conversion-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-calc-half-even-display-conversion-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-calc-half-even-display-conversion-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-calc-half-even-display-conversion-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-calc-half-even-display-conversion-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-calc-half-even-display-conversion-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-calc-half-even-display-conversion-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
