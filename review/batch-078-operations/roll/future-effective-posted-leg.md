# Future-effective posted leg

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [FINANCE-DESIGN.md](../../../rust/crates/domains/finance/FINANCE-DESIGN.md)

**Typed input / prestate:** LedgerReceipt W FutureDate

**Decision / exact output:** Keep outside actual interval despite commitment

**Qualification and no-effect condition:** Do not expand cut by committed status

**Legacy compatibility:** Keep legacy rolling endpoints and historical records; do not convert missing or unverified period actuals into zero or qualified postings.

## Acceptance cases

### B078-roll-future-effective-posted-leg-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-roll-future-effective-posted-leg-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-roll-future-effective-posted-leg-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-roll-future-effective-posted-leg-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-roll-future-effective-posted-leg-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-roll-future-effective-posted-leg-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-roll-future-effective-posted-leg-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-roll-future-effective-posted-leg-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-roll-future-effective-posted-leg-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-roll-future-effective-posted-leg-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-roll-future-effective-posted-leg-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-roll-future-effective-posted-leg-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
