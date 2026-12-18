# Batch 110: backup, recovery and activation proof

Design only at [pinned Vimbai source](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d). The [acceptance register](BATCH-110-EXPLICIT-FIXTURES.md) specifies synthetic fixtures; none was run. The 1,767 exact repository paths registered through Batch 109 are unchanged. This pass reviews selected existing companions and does not launch recovery or publish data.

## Required state and evidence

| State | Owner and evidence | Not implied |
|---|---|---|
| Scheduled or Recorded | Backup catalog request and metadata | Actual archive, authentic bytes, recovery success |
| VerifiedArchive | Authenticated exact bytes, bounded declared format, matching Book scope, named cut and family manifest | Loading, readiness, current enrollment |
| StagedRestore | Fresh isolated destination with explicit target ownership, schema and readback barriers | Route activation or active write authority |
| QualifiedReadback | Independent semantic comparison, exact original IDs/amounts/edges and approved authority transforms | Retaining writes after the archive cut, external proof of delivery |
| AuthorizedActivation | Current scoped approval, unique expected route generation, target digest and current source watermark | Automatic fallback or any destructive rewind |
| ObservedActive | Independently visible activation record, current write fence and accepted effects at new target | Full estate certification beyond what the stated manifest covers |

Use one scoped RecoveryId and decision digest through each phase. A changed target, cut, approved transform or schema/profile requires new authorization, not a retry of the earlier operation. Report Unknown after loss of response until original custody/publication/activation outcomes are independently inspected. Reconcile intermediate durable writes without treating a command failure or missing output as proof nothing happened.

### Cross-backend mandates

- Ledger-only provenance does not certify restored sessions, outboxes, extension state, or full service eligibility. Preserve legacy field/wire surfaces; include coverage, expired/revoked identity, staged artifacts and repair records as typed and separate.
- Authenticate bytes before interpreting business data. Independently verify the actual staged target, exact monetary invariants and lineage. No success message, digest of a backup identifier, manifest alone or platform health signal substitutes for a restored readback.
- Postgres recovery targets fresh private schema with durability and single isolated publication, and SQLite candidates must be independently readable without required WAL. File-backed staging is governed by evidenced platform guarantees, not inferred power-loss or cross-process support. Readiness of one backend cannot qualify another.
- A restored device or replica is historical custody until fresh authorized enrollment is independently established. Signed receipts and replay evidence cannot be upgraded or rebound to a different operation because values match.
- Protect irreversible effects after route activation. Never roll back through a restored cut that would discard newer posted effects. If ambiguity blocks classification, freeze affected writes or recover forward. Restore permissions and route approval are different operations.

Existing tests and command shapes are preserved. No real data copied or loader executed. Proposed acceptance must use synthetic inputs, exact backend/fixture identities and current independently observed receipts.

## Reconciled existing designs

The Data design now explicitly keeps compatibility backup metadata apart from authenticated archive bytes. The Database design treats each backend's publish boundary and independent readback as separate gates. The API Server design requires separate Verify, PublishIsolated and Activate authority, and the Ledger Services design preserves original ownership and amounts without borrowing control-account tolerances. The tracked source retains its exact kernel-balance rule; tolerances in control-account legacy reports are not posting rules.
