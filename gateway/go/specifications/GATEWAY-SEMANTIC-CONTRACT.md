# GATEWAY SEMANTIC CONTRACT

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 94\. Gateway specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/GO-GATEWAY-DESIGN.md#L3054) · Git blob 98e89928a9ed6436baae1820b5f042bf28bcac44. [Reconciled master](../GO-GATEWAY-DESIGN.md) · [Implementation and non-regression gates](../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Bind a normalized request to RouteRevision, verified actor, exact target scope and OperationId; separate edge decision, transport status and owner outcome

## Existing behavior and boundary

Pinned Go configuration describes both preserving and stripping a route prefix. JSON-loaded omitted strip mode is a compatibility default distinct from an explicit false. Test existing base and prefixed/versioned route behavior independently on the exact candidate, and qualify scope and owner proof separately from forwarding. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/config/config.go#L161).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Forward admitted intent and stop at downstream timeout; response cannot claim either commit or no effect without owner evidence

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
