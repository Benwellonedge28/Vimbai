# MONETARY WIRE CONTRACT

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 159\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4503) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Preserve currency/coefficient/scale and context under an admitted exact carrier.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Reject ambiguous float carrier instead of rounding exact monetary data silently.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Implementation upgrade

Qualify wire round trips using the original coefficient, scale, and currency; a display renderer may round locally but cannot feed that rendered amount back into an authoritative write as the original.

## Proposed acceptance (NotRun)

Round-trip USD coefficient 123456789012345678901550001 at scale 6 through a JSON client; verify unchanged coefficient, scale and currency. Send same value as a floating JSON number and assert refusal before owner call.
