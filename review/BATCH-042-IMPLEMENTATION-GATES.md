# Batch 042 implementation handoff

**Design only. No execution evidence.** Start with the [implementation rules from Batch 040](BATCH-040-IMPLEMENTATION-GATES.md) and [preservation cases from Batch 041](BATCH-041-IMPLEMENTATION-GATES.md). This batch distinguishes 230 proposed exact master-listed files from 290 independent supplemental acceptance contracts. Some master trees list only directories and some reviewed named paths remained outside this slice. No implementation/test source was added.

## Work order and expected witness

| Slice | Build or characterize first | Authoritative evidence before enabling |
|---|---|---|
| Identity, Tenancy | Keep login, tenant membership, exact Book association, role/permission and entitlement separate, and preserve revoked historical records without reviving rights. | Identity verifier witness, current Tenancy scope and independent Access Control/Security decision: one does not replace another. |
| Events, Automation, Reporting | Preserve named legacy carrier and pagination/result shape. Accept delivery or schedule/job status as their own observable phases. | Runtime generation and lease, effect owner's receipt, source cut and explicit coverage for each report. |
| Documents, Data, Finance | Verify document revision/range, archive bytes and isolated restore cut. Bind finance assumptions and declare projections advisory. | Owner-approved document/custody and archive provenance/readback; no authority inferred from exact numerical agreement. |
| Payables, Receivables | Freeze stable parties, obligation IDs, source revisions and exact open amounts/allocations. Stage transfers of authority only through verified compatible migration. | Invoice/measurement, payment observation, obligation application and Ledger posting are independently qualified. No money movement authorized. |
| Taxation, Equity | Preserve versioned actual determinations or share events separately from scenario and administrative intent. | Scope-qualified decision plus separately observed filing, settlement or posting as applicable. No real filing, legal conclusion or release from a fixture. |

## Regression gates

- Use canonical Money, currency and units; include cross-scope, absent vs zero and large-coefficient inputs in appropriate suites. Maintain the owner's original operation ID and exact scope when resolving a timeout. A divergent digest is a conflict, not a second effect.
- Use explicit recorded/effective cuts and partial/unavailable coverage when authorities or partitions are missing. A list missing an item past a legacy cap does not prove the item absent. An ACK does not advance the domain or consumer frontier; a successfully formatted report is not proof of report production or scheduling.
- Document restore qualification must verify the actual archive bytes and unpack into a separately identified staging target. Confirm expected scope, cut, sample readback, exact quantities and receipt continuity independently. The source stays authoritative until approved cutover. Metadata hashes and file counts do not satisfy this gate.
- In synthetic AP/AR acceptance, record before/after exact principal, applied and pending amounts, and direct lookup of independently owned ledger receipt where expected. Compare parties/Book/currency/source IDs, not just the same total. An unqualified proposed rule or inferred FX must not mutate recognized state.
- Use bounded scopes, transport/profile version, demand, artifact digest and exact gate expected result. Safe Rust only for subsequent authored implementation. Do not activate new features or replace compatibility paths until the applicable profile has independent Pass evidence. Tests, builds, CI jobs and production checks were not run in this design batch.
