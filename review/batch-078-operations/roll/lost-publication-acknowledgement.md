# Lost publication acknowledgement

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [FINANCE-DESIGN.md](../../../rust/crates/domains/finance/FINANCE-DESIGN.md)

**Typed input / prestate:** OperationId ReceiptStore

**Decision / exact output:** Resolve original to Committed Rejected or Unknown

**Qualification and no-effect condition:** Unknown never justifies fresh-ID write

**Legacy compatibility:** Keep legacy rolling endpoints and historical records; do not convert missing or unverified period actuals into zero or qualified postings.

## Acceptance cases

### B078-roll-lost-publication-acknowledgement-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-roll-lost-publication-acknowledgement-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-roll-lost-publication-acknowledgement-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-roll-lost-publication-acknowledgement-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-roll-lost-publication-acknowledgement-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-roll-lost-publication-acknowledgement-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-roll-lost-publication-acknowledgement-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-roll-lost-publication-acknowledgement-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-roll-lost-publication-acknowledgement-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-roll-lost-publication-acknowledgement-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-roll-lost-publication-acknowledgement-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-roll-lost-publication-acknowledgement-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
