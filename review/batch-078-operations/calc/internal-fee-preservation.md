# Internal fee preservation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [CALCULATIONS-DESIGN.md](../../../rust/crates/calculations/CALCULATIONS-DESIGN.md) · [TREASURY-DESIGN.md](../../../rust/crates/domains/treasury/TREASURY-DESIGN.md)

**Typed input / prestate:** PairedTransferLegs QualifiedFeeLine

**Decision / exact output:** Net only paired principal; keep fee separately

**Qualification and no-effect condition:** Unproven fee cannot be inferred from mismatch

**Legacy compatibility:** Keep Treasury cash-management liquidity calculations unchanged; use explicit exact calculation with pinned inputs on the opt-in forecast surface.

## Acceptance cases

### B078-calc-internal-fee-preservation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-calc-internal-fee-preservation-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-calc-internal-fee-preservation-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-calc-internal-fee-preservation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-calc-internal-fee-preservation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-calc-internal-fee-preservation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-calc-internal-fee-preservation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-calc-internal-fee-preservation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-calc-internal-fee-preservation-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-calc-internal-fee-preservation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-calc-internal-fee-preservation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-calc-internal-fee-preservation-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
