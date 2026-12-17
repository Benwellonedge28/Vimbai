# Offline conversion proposal

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-083-PREVENTIVE-MAINTENANCE-HANDOFF.md) · [Source trace](../../BATCH-083-SOURCE-TRACE.md).

**Scope and design owners:** [work-orders.md](../../../rust/crates/domains/maintenance/docs/planning/work-orders.md) · [AUTOMATION-DESIGN.md](../../../rust/crates/domains/automation/AUTOMATION-DESIGN.md)

**Typed input / prestate:** DeviceScope LocalIntent CandidateRev

**Decision / exact output:** Retain provisional proposal; recheck authority after reconnect

**Qualification and no-effect condition:** Transport ACK never commits work order

**Legacy compatibility:** Keep existing planning and policy boundaries; cycle-qualified ordering is an explicit opt-in.

## Acceptance cases

### B083-order-offline-conversion-proposal-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B083-order-offline-conversion-proposal-02: scope

Change the Book, asset, cycle or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B083-order-offline-conversion-proposal-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B083-order-offline-conversion-proposal-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B083-order-offline-conversion-proposal-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B083-order-offline-conversion-proposal-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B083-order-offline-conversion-proposal-07: exact-replay

Repeat identical identity and digest; no new effect.

### B083-order-offline-conversion-proposal-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B083-order-offline-conversion-proposal-09: interleaving

Race a meter correction, policy revision or competing work-order request; prove exactly one eligible mutation or a stable read.

### B083-order-offline-conversion-proposal-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B083-order-offline-conversion-proposal-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B083-order-offline-conversion-proposal-12: owner-isolation

Assert no equipment activation, stock movement, funds transfer or ledger mutation from this workflow.
