# Policy expiry on staged scenario

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [BUDGETING-DESIGN.md](../../../rust/crates/domains/budgeting/BUDGETING-DESIGN.md) · [MASTER-BUDGETING.md](../../../rust/crates/domains/budgeting/docs/MASTER-BUDGETING.md)

**Typed input / prestate:** ScenarioRev StageReceipt PolicyEpoch

**Decision / exact output:** Recheck policy when publishing; retain staged content privately until eligible

**Qualification and no-effect condition:** Expired approval cannot become a publish receipt

**Legacy compatibility:** Keep legacy forecast creation, update and roll and scenario routes; a forecast row edited by update_actual is not an immutable certified actuals cut.

## Acceptance cases

### B078-forecast-policy-expiry-on-staged-scenario-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-forecast-policy-expiry-on-staged-scenario-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-forecast-policy-expiry-on-staged-scenario-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-forecast-policy-expiry-on-staged-scenario-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-forecast-policy-expiry-on-staged-scenario-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-forecast-policy-expiry-on-staged-scenario-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-forecast-policy-expiry-on-staged-scenario-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-forecast-policy-expiry-on-staged-scenario-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-forecast-policy-expiry-on-staged-scenario-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-forecast-policy-expiry-on-staged-scenario-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-forecast-policy-expiry-on-staged-scenario-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-forecast-policy-expiry-on-staged-scenario-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
