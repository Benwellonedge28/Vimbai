# Comparative statement simulations

Pinned source: [rust/crates/calculations/ratios_statements/src/comparative.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/comparative.rs). Git blob `77e1b1cef492ff9cddeaac78ea3af99c574449f9`.

**Observed at the pin.** generate_periods uses synthetic10m and linear five-percent step; analyze clamps1–10 and gates trend/ratios; horizontal_items uses last two periods or empty.

**Implementation and preservation contract.** Label generated figures synthetic; preserve clamp and distinct standalone response shapes.

**Acceptance and floor.** Request0/11 yields1/10 periods; five periods ends12m; one-period horizontal empty; negative actual-budget signed.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Require observed paired periods

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `77e1b1cef492ff9cddeaac78ea3af99c574449f9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ratios Statements qualifies metrics; Reporting owns selected snapshot.

**Typed input and preconditions:** Entity, MetricVersion, prior and current period bounds, source revisions, exact amounts and common currency/unit.

**Required result:** Require distinct ordered compatible periods; report current minus prior and exact change divided by prior. Zero base yields UndefinedZeroBase with the exact delta retained.

**Failure/no-effect boundary:** Generated demo estimates, inconsistent periods or unresolved FX provide no qualified comparison.

**Acceptance cases (NotRun):**

- B103-11-A: Current USD 500 versus prior 400 gives delta 100 and exact ratio 1/4.
- B103-11-B: Prior 0 and current 10 yields delta 10 and undefined change; legacy synthetic base does not qualify.
