# LOGISTICS INTEGRATION

**Batch 075 implementation handoff reconciliation.** Track exact authorized origin dispatch, transit, destination acceptance and origin return by scoped slices. See [operation contracts](../../../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 163\. Domain integration documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4686) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../../../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Bind shipment identity and authoritative event sequence at an appropriate cut.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Duplicate transport ACK does not mark delivered; compare owner receipt.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Implementation upgrade

Represent a corrected shipment observation as an explicit successor of the original event, but derive delivered coverage only from independently accepted evidence under the queried cut.

## Proposed acceptance (NotRun)

Mock event E1 reports 8 packages, correction E2 reports 7, carrier acknowledgment arrives twice. Original cut shows 8 observed, later cut 7 observed; verified delivered remains unknown without receiving evidence.
