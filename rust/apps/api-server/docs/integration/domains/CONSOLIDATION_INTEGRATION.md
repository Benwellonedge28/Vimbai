# CONSOLIDATION INTEGRATION

**Batch 066 implementation handoff reconciliation.** Only qualified corresponding open balances at compatible cut may form group-only elimination; local amounts and earlier artifacts are untouched. See [operation contracts](../../../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 163\. Domain integration documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4679) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../../../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Pass approved entity scope, aligned cuts and elimination policy refs.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

A foreign entity or differing cut cannot silently disappear from totals.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Implementation upgrade

When approved member scope is complete but fiscal cuts differ, emit the reconciliation blocker without dropping, translating or eliminating the unmatched balances; approved policy reference remains attached to the draft.

## Proposed acceptance (NotRun)

Member A's USD100 is June and member B's USD100 is May; report cut mismatch and isolated balances rather than a zero consolidated adjustment. No member ledger changes.
