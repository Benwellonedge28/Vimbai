# Migration manifest

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [FINANCE-DESIGN.md](../../../rust/crates/domains/finance/FINANCE-DESIGN.md)

**Typed input / prestate:** LegacyIds LegacyBlobDigests TargetSchema

**Decision / exact output:** Seal complete ordered inventory and mappings before cutover

**Qualification and no-effect condition:** Unresolved key or digest blocks cutover

**Legacy compatibility:** Keep legacy rolling endpoints and historical records; do not convert missing or unverified period actuals into zero or qualified postings.

## Acceptance cases

### B078-roll-migration-manifest-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-roll-migration-manifest-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-roll-migration-manifest-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-roll-migration-manifest-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-roll-migration-manifest-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-roll-migration-manifest-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-roll-migration-manifest-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-roll-migration-manifest-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-roll-migration-manifest-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-roll-migration-manifest-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-roll-migration-manifest-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-roll-migration-manifest-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
