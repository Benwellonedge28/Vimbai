# REQUEST CONTRACT

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 159\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4493) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Normalize only schema-declared fields; correlation does not confer authority or replay identity.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Unsupported required qualifier refuses before application invocation.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Implementation upgrade

Keep client correlation and logical owner operation references in separate typed fields; normalize declared location fields without altering opaque caller identifiers or turning empty content into absent evidence.

## Proposed acceptance (NotRun)

Two benign requests share display correlation but have distinct operation references and an explicitly empty optional note on one request. Preserve both identities and the schema-defined empty note; no implicit collapse or owner call during normalization.
