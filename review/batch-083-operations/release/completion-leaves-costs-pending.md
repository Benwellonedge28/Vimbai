# Completion leaves costs pending

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-083-PREVENTIVE-MAINTENANCE-HANDOFF.md) · [Source trace](../../BATCH-083-SOURCE-TRACE.md).

**Scope and design owners:** [authority-boundaries.md](../../../rust/crates/domains/maintenance/docs/architecture/authority-boundaries.md) · [ASSETS-DESIGN.md](../../../rust/crates/domains/assets/ASSETS-DESIGN.md)

**Typed input / prestate:** CompletionReceipt OptionalCostSources

**Decision / exact output:** Show operational result and independent pending cost qualification

**Qualification and no-effect condition:** No cost, expense classification or posting implied

**Legacy compatibility:** Preserve asset valuation/disposal behavior; it is not evidence of actual physical condition.

## Acceptance cases

### B083-release-completion-leaves-costs-pending-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B083-release-completion-leaves-costs-pending-02: scope

Change the Book, asset, cycle or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B083-release-completion-leaves-costs-pending-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B083-release-completion-leaves-costs-pending-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B083-release-completion-leaves-costs-pending-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B083-release-completion-leaves-costs-pending-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B083-release-completion-leaves-costs-pending-07: exact-replay

Repeat identical identity and digest; no new effect.

### B083-release-completion-leaves-costs-pending-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B083-release-completion-leaves-costs-pending-09: interleaving

Race a meter correction, policy revision or competing work-order request; prove exactly one eligible mutation or a stable read.

### B083-release-completion-leaves-costs-pending-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B083-release-completion-leaves-costs-pending-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B083-release-completion-leaves-costs-pending-12: owner-isolation

Assert no equipment activation, stock movement, funds transfer or ledger mutation from this workflow.
