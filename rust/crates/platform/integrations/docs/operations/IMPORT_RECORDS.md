# IMPORT RECORDS

**Batch 072 implementation handoff reconciliation.** Keep both artifact appearances and native row identity; changed digest without qualified revision cannot replace prior evidence. See [operation contracts](../../../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Keep raw formats, identifiers and unknown rows; ambiguous scope, missing equity or unmatched control blocks admission, never guess by label. See [operation contracts](../../../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 96\. Operational documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3303) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Pin qualified source cut and chunk digests, validate exact mapping, publish sealed staged dataset under named owner.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Partial input cannot post or claim completed import; fixture omitted extent prevents activation.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
