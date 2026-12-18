# Correction above threshold

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-083-PREVENTIVE-MAINTENANCE-HANDOFF.md) · [Source trace](../../BATCH-083-SOURCE-TRACE.md).

**Scope and design owners:** [MAINTENANCE-DESIGN.md](../../../rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md) · [preventive.md](../../../rust/crates/domains/maintenance/docs/strategies/preventive.md)

**Typed input / prestate:** OriginalReading VerifiedReplacement CycleCandidate

**Decision / exact output:** Mark existing candidate for reevaluation under original identity

**Qualification and no-effect condition:** Never erase authorized order through telemetry correction

**Legacy compatibility:** The pinned Maintenance master is a design. This proposal does not change underlying asset data or claim meter runtime support.

## Acceptance cases

### B083-meter-correction-above-threshold-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B083-meter-correction-above-threshold-02: scope

Change the Book, asset, cycle or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B083-meter-correction-above-threshold-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B083-meter-correction-above-threshold-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B083-meter-correction-above-threshold-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B083-meter-correction-above-threshold-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B083-meter-correction-above-threshold-07: exact-replay

Repeat identical identity and digest; no new effect.

### B083-meter-correction-above-threshold-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B083-meter-correction-above-threshold-09: interleaving

Race a meter correction, policy revision or competing work-order request; prove exactly one eligible mutation or a stable read.

### B083-meter-correction-above-threshold-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B083-meter-correction-above-threshold-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B083-meter-correction-above-threshold-12: owner-isolation

Assert no equipment activation, stock movement, funds transfer or ledger mutation from this workflow.
