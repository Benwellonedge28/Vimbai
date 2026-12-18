# Consolidation, eliminations and goodwill models

Pinned source: [rust/crates/calculations/ratios_statements/src/consolidation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/consolidation.rs). Git blob `c0e7e953d78f6bd68315d05da4b080478d8d5187`.

**Observed at the pin.** Uses fixed parent inputs; weights subsidiary revenue/profit but not assets/liabilities; deducts intercompany sales, average NCI percentage differs from dedicated NCI; fixed goodwill inputs and floor.

**Implementation and preservation contract.** Preserve separate legacy formulas with explicit synthetic assumptions, not authoritative group, acquisition or ledger evidence.

**Acceptance and floor.** Unequal subsidiary shares distinguish average versus individual NCI; ownership changes revenue but not assets; unmatched categories and negative goodwill separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Bind ownership and currency to group cut

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c0e7e953d78f6bd68315d05da4b080478d8d5187`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting approves ownership, eliminations and policy; Calculations validates typed handoff.

**Typed input and preconditions:** GroupScope, SubsidiaryFact set, ownership revision, elimination evidence, SnapshotCut and optional FX revision.

**Required result:** Require matched subject and cut, exact fractions between zero and one inclusive, and explicit functional-to-presentation quote when currencies differ. Produce qualified ordered inputs, not a consolidated journal.

**Failure/no-effect boundary:** Synthetic parent values, missing quote, missing ownership or inconsistent cut return separate failures.

**Acceptance cases (NotRun):**

- B103-12-A: Ownership update after cut leaves previous fraction on the frozen result.
- B103-12-B: Parent USD and subsidiary EUR with the same nominal number still fail if FX evidence is missing.
