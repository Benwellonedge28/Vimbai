# Ownership

This file owns the Rev122 acceptance suites for the remaining Maintenance design families.

# Does not own

This file does not own approval of physical work, policy, protected actions, models, financial recognition or evidence supplied by another domain.

# Invariants

Maintenance is design-only at the pin. Illustrative quantities are synthetic. Require scope and source revision for each owner claim, not merely a matching amount or boolean status.

# Integration

```text
reviewed civilian fixture records, governed clocks and typed owner replies
   ↓
Maintenance Rev122 acceptance suite
   ↓
crate and integration test runners
```

# Scalability

No semantic limit is imposed on valid history. Exercise multi-page replay at a pinned watermark and verify bounded processing.

# Determinism

Run each case in original, reversed delivery and retry order with explicit cutoff/editions; equivalent qualified inputs must yield identical canonical results.

# Resource safety

Use safe Rust, isolated fixtures and no physical commands. Restart after persisted state before replay; pre-dispatch invalid input must cause no downstream effect.

# Errors

Assert validation, absence, incompatibility, owner rejection and unknown outcomes independently. No simulation outcome qualifies physical operation.

# Serialization

Snapshot statuses, IDs, units, revisions and output ordering; decode previous-version payloads through an explicit compatibility path.

# Testing

## Handoff qualification

M122-B: verify a 10-hour partition into 3 available, 1 planned, 2 unplanned, 3 restricted and 1 unknown without overlaps.

Pinned owner: `rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All ten new cases are **NotRun**. Existing Assets, Budgeting, Costing and Workflow tests exercise pinned neighboring implementations only. In particular, repository Costing writes the cost entry before updating the job aggregate; Budgeting’s legacy variance path substitutes zero for missing account spend. These behaviors are preserved at the pin, not promoted to proof of qualified aggregate or actual coverage.

### M122-A

**Exposure and censoring.** Start with three eligible units: one failed after 100 h, one withdrawn at 80 h, and one observed for 120 h without failure. Preserve all 300 evidenced hours for the specified simple exposure cohort, exactly one observed failure, and distinct censoring reasons; a repeated report for the same episode adds neither failure nor exposure. Reject a cycles-based observation in this hour-based cohort rather than convert. Model validation remains a separate owner receipt.

### M122-B

**Partial and unknown availability.** Require the service window [08:00,18:00). Accept available [08:00,11:00), planned outage [11:00,13:00), overlapping unplanned outage [12:00,14:00), and restricted [14:00,17:00). Configure outage precedence as unplanned over planned: expect 3 h full, 1 h planned, 2 h unplanned, 3 h restricted and 1 h unknown. Count no overlap twice; full availability alone is 3/10. Empty required service yields NotApplicable.

### M122-C

**Evidence does not confirm a fault.** Replay a duplicated indication and a late correction for an ordinary equipment observation; preserve one accepted observation identity, both revisions, and pending findings when calibration epoch differs. A plausible match, anomaly or missing sample cannot confirm a fault or release equipment; accept a later separately scoped qualified finding without overwriting original evidence.

### M122-D

**Lost downstream reply and wrong evidence.** Dispatch one permitted operation with a frozen scope and simulate a lost reply following independently durable receipt. Recover through lookup using original operation ID, with no second business effect. Reject cross-Book or changed-payload receipts and distinguish accepted intake, owner outcome and posted financial evidence. Run the same envelope tests against every integration namespace without implying a backend passed.

### M122-E

**Hands-on repair is not restoration.** Replay timeline evidence where diagnosis consumes 20 min, hands-on repair 40 min and separately recorded waiting 30 min, with no competent release yet. Preserve typed durations; restoration remains open at explicit cutoff. Reject a reversed interval. An approved release later closes restoration from the original qualifying start, not from repair completion.

### M122-F

**Estimate, actual and aggregate.** Given USD 120 projected, a USD 60 approved charge, a cost line receipt and no qualified refreshed job total, show estimate and line separately and aggregate outcome unresolved. For a USD 100 budget line with no actuals coverage, do not display USD 100 available or spend of zero. Internally different currencies require separate buckets or explicit owner conversion evidence.

### M122-G

**Infeasible cheap option.** Compare two ordinary maintenance schedule proposals: lower-cost A with missing mandatory owner restriction evidence and B with all mandatory constraints qualified. Exclude A from recommendations and retain reason; show B as advisory only. Remove B qualification and return no qualified candidate, not the best nominal score.

### M122-H

**Effectiveness after closure.** Given two competing causal explanations and a closed action reference with no effectiveness observations, keep causality status and effectiveness unresolved. Attach a later qualified review to one configuration edition only; replay of a different edition must not reuse that conclusion.

### M122-I

**Profile edition and Book scope.** Evaluate authorized civilian equipment records under Personal, Household, Community, Hustle, Sole Trader and Company contexts through the same profile resolver. Missing or colliding edition is unresolved; profile selection does not add access, confer release or authorize work. Historical records continue to resolve the pinned edition.

### M122-J

**Measured resource is not a filing.** Record 5 L measured consumption for one work revision, an estimate for another, and one observed waste record. Keep quantity provenance and no linked disposition or filing. Replaying a superseded observation does not add volume; nonmatching units require a qualified conversion or explicit unresolved outcome.
