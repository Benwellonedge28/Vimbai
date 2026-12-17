# Deterministic subtotal merge

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [CALCULATIONS-DESIGN.md](../../../rust/crates/calculations/CALCULATIONS-DESIGN.md) · [TREASURY-DESIGN.md](../../../rust/crates/domains/treasury/TREASURY-DESIGN.md)

**Typed input / prestate:** DisjointChunkSet ExactSubtotals Manifest

**Decision / exact output:** Require exact coverage; merge and carry once

**Qualification and no-effect condition:** Duplicate or missing chunk blocks publication

**Legacy compatibility:** Keep Treasury cash-management liquidity calculations unchanged; use explicit exact calculation with pinned inputs on the opt-in forecast surface.

## Acceptance cases

### B078-calc-deterministic-subtotal-merge-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-calc-deterministic-subtotal-merge-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-calc-deterministic-subtotal-merge-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-calc-deterministic-subtotal-merge-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-calc-deterministic-subtotal-merge-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-calc-deterministic-subtotal-merge-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-calc-deterministic-subtotal-merge-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-calc-deterministic-subtotal-merge-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-calc-deterministic-subtotal-merge-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-calc-deterministic-subtotal-merge-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-calc-deterministic-subtotal-merge-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-calc-deterministic-subtotal-merge-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
