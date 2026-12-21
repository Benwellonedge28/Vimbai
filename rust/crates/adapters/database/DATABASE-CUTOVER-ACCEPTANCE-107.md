# Ownership

This file owns isolated storage cutover scenarios for the Rev107 database adapter contracts.

# Does not own

This file does not own live provider qualification, production authority or Rules of Accounting.

# Invariants

Run against explicitly named backend capabilities, current authorization and fixed synthetic scope. Record actual checked evidence and keep the prior active generation unchanged through staging.

# Integration

```text
Synthetic source cut and staged artifact
   ↓
Database adapter acceptance harness
   ↓
Independent capability and restore evidence
```

# Scalability

No semantic limit is imposed on backup populations. Check boundary pages and a controlled resume from a delayed segment.

# Determinism

Use fixed identifiers, starting cut and provider profile, and repeat with reordered physical storage and interrupted workflow.

# Resource safety

Use isolated test namespaces and strict resource budgets. Never touch active Book data or credentials.

# Errors

Keep Pass, Failed, Blocked and NotRun separate from harness summary. A missing integration environment cannot qualify a provider.

# Serialization

Persist exact Money, scoped IDs, cuts, receipts and observed failure result; do not retain real credentials or records.

# Testing

## Handoff qualification

Before qualifying cutover, compare exact scoped records, field states, and directed source edges from independent readback. Inject interruption between record and edge staging; current routing must stay unchanged until the staged generation verifies. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

Baseline `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`: harness reported 103 passing tests (32 Ledger Core, 20 Ledger Services, 51 Database). One PostgreSQL recovery integration body returned early without a fixture, so 102 bodies were exercised and PostgreSQL recovery remains NotRun. The following new cases also remain NotRun.

## DB107-01

**Backup | NotRun.** Force a per-kind export boundary with a required record beyond that boundary. Do not mark Complete until the full cut and edge inventory have been read; compare final reopened bytes before reporting integrity.

## DB107-02

**Book Binding | NotRun.** Import a Company Book using an existing Personal Book display name and conflicting component ID. Do not combine scopes or copy grants; stage only when all ID mappings and fresh Books authority qualify.

## DB107-03

**Document Binding | NotRun.** Keep an accepted edition pointing to its original bytes when a later edition is staged. Mutating a staged attachment without changing its advertised length must fail finalization and leave the prior edition intact.

## DB107-04

**Event Binding | NotRun.** Lose reply after atomic domain state and outbox commit. On recover, find original receipt and one outbox entry; repeated consumer receipt yields one effect. If a backend cannot support atomic binding, report unsupported rather than silently split it.

## DB107-05

**Ledger Binding | NotRun.** Lose the reply after commit. Resolve original posting by effect identity and scope; prove one journal, one receipt, unchanged line IDs and exact Money. Same total with changed line provenance stays a mismatch.

## DB107-06

**Records | NotRun.** Run two updates against expected revision 4; exactly one advances to 5. A retry using the same accepted effect ID returns its original receipt; cross-Book identical local IDs are independent.

## DB107-07

**Relationships | NotRun.** Query a cyclic graph with limits and resume from its saved frontier. A revoked endpoint grant invalidates resumed visibility. A re-linked edge with the same total count cannot satisfy the original restore manifest.

## DB107-08

**Schema | NotRun.** Migrate a field with absent, explicit null, zero and high-precision nonzero values; require an exact round trip, valid scope constraints and negative writes on each advertised provider.

## DB107-09

**Snapshots | NotRun.** Start a pinned page scan and publish a new active generation. A valid continuation cannot see rows from the new generation; once expired it requires a new disclosed query.

## DB107-10

**Recovery | NotRun.** Interrupt restore after records and before edges. Old generation stays active; resumption preserves exact IDs and restores each edge once before independent verification.

## DB107-11

**Restoration | NotRun.** A candidate with exact amounts but one wrong owner link must fail activation. Correct candidate against a target head that has since changed is also blocked pending explicit reconciliation.

## DB107-12

**Verification | NotRun.** No live PostgreSQL fixture records its recovery-body result as NotRun even when the test harness exits green. Required operational and transactional cases must run on the target profile before qualification.
