# PG-REOPEN-DURABILITY: PostgreSQL deployment

**Status:** Proposed / NotRun. The deployment role requires real PostgreSQL profile evidence. No requirement is waived when the fixture is unavailable.

## Comparison

Use closed synthetic baseline with admitted write, shutdown/reopen and independently verify exact ownership state.

## Required independent evidence

Read one approved durable transaction and expected receipt through restarted connection under matching schema.

Use only isolated synthetic fixtures. Compare control and contrast under the same pinned candidate, backend revision, driver/config identity, policy revision and admitted source cut. Retain original operation identity for uncertain effects. Mark unavailable mandatory evidence Blocked or NotRun; an unsupported optional capability is permitted only when the release does not advertise it.

## Pinned source context

[postgres_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs) (blob `5a34b5158e04a62dd675b11dfde7d759894f8bb2`). These references do not certify the provider or this case. See [the source observations](../BATCH-028-SOURCE-EVIDENCE.md) for proven scope.
