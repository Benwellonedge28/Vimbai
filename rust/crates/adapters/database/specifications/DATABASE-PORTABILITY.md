# DATABASE PORTABILITY

**Batch 076 implementation handoff reconciliation.** Use explicit version and manifest byte coverage; support read-only minimized packages without importing authority or re-deriving hidden relationships. See [operation contracts](../../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 93\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/DATABASE-DESIGN.md#L3362) · Git blob 3e60708989f9e4723f9693ecc54dbff2e7c42c10. [Reconciled master](../DATABASE-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Logical export binds schema fingerprint, canonical type registry and source stable identities; importer verifies exact semantic support

## Existing behavior and boundary

The pinned PostgreSQL compatibility fixture can skip when its database is unconfigured. A skipped fixture cannot qualify this provider, and existing storage profiles must remain distinct. Restoration is a separate data qualification gate. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs#L379).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Preserve source IDs and decimal scale across platforms; missing target type refuses before activation.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
