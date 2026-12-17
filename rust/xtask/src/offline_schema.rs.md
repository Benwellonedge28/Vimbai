# Offline schema static comparison

Source: [rust/xtask/src/offline_schema.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/offline_schema.rs). Pinned Git blob `7d21cef2e6aa6979d337a0aea011cca150d55a40`.

**Observed source behavior:** created_tables and written_columns infer declared fresh-create columns and referenced insert fields from database_helper.dart; missing_on_a_fresh_install_at returns findings or a read error.

**Continuation and compatibility contract:** Keep helper input as read-only; deterministic table and column output. Proposed expanded gate must preserve current parser outputs and identify unsupported SQL/statement forms, not invent coverage. Do not touch stores.

**Acceptance and proof limit:** Fixture for a column only added on upgrade is flagged; table with no CREATE and parser ambiguity have separate outcomes. Fresh-install static analysis cannot prove upgrade, encryption, transaction atomicity or recovery.

Design-only; runtime evidence NotRun.


## Batch 101 readiness rider: Static comparison gates only

[Review scope](../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `7d21cef2e6aa6979d337a0aea011cca150d55a40`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** xtask checks source shape, not Flutter or database runtime.

**Typed input and preconditions:** DbHelperSource, FreshCreateColumns, ObservedWrites, ScannerScope.

**Required result:** Keep missing-column coverage and require separate live cold-start/upgrade fixtures for capability release.

**Failure/no-effect boundary:** Unparsed input or missing relevant writes cannot certify complete path. Static pass is not recovery proof.

**Acceptance cases (NotRun):**

- B101-19-A: Column added only in upgrade appears as missing from fresh create.
- B101-19-B: Static match can coexist with interrupted local save; require independent real fixture.


## Batch 105 readiness rider: Separate static write coverage from upgrade parity

[Review scope](../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7d21cef2e6aa6979d337a0aea011cca150d55a40`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** CI static guard plus application runtime qualification.

**Typed input and preconditions:** Pinned Dart revision, supported installed versions, fresh-create schema, upgrade traces, representative data and SQLite backend identity..

**Required result:** Retain static written-column check. Qualify runtime fresh plus every supported migration path using constraints, indexes, exact rows, Book scoping and crash recovery evidence.

**Failure/no-effect boundary:** Source scan pass is not proof all devices open safely. Missing upgrade evidence is NotRun; preserve original copy until supported restore exists.

**Acceptance cases (NotRun):**

- B105-08-A: Fresh and upgraded installations can read the same scoped test journal and preserve exact cents, with separate receipts.
- B105-08-B: Schema check passes but upgraded journal scope is missing: runtime qualification fails and stops activation.
