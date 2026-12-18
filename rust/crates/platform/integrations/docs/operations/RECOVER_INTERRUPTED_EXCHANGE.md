# RECOVER INTERRUPTED EXCHANGE

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 96\. Operational documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3308) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Verify previously admitted bytes, last confirmed exact progress and phase receipt before reopening exchange; reset transport lease only.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Network handoff cannot advance completed import/export marker; fixture interrupted upload resumes only verified prefix.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
