# FIXTURE-SCOPE-BINDING: Memory/scripted harness

**Status:** Proposed / NotRun. This is a harness qualification only. It cannot close any physical provider release gate.

## Comparison

Use two synthetic scopes with colliding display names and distinct owner IDs; prove exact separation.

## Required independent evidence

Synthetic fixtures prove expectations only; failure to exercise real provider scope keeps release gate open.

Use only isolated synthetic fixtures. Compare control and contrast under the same pinned candidate, backend revision, driver/config identity, policy revision and admitted source cut. Retain original operation identity for uncertain effects. Mark unavailable mandatory evidence Blocked or NotRun; an unsupported optional capability is permitted only when the release does not advertise it.

## Pinned source context

[every_store_keeps_the_same_rules.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/every_store_keeps_the_same_rules.rs) (blob `2e3699c556c8564c0dd83eaa75ec4ecb95919ee2`); [doors.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/doors.rs) (blob `869eded18f097594900bdd9cecad7dedfb4e2bdf`). These references do not certify the provider or this case. See [the source observations](../BATCH-028-SOURCE-EVIDENCE.md) for proven scope.
