# CONFIGURATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 105\. Supporting design documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/GO-GATEWAY-DESIGN.md#L3458) · Git blob 98e89928a9ed6436baae1820b5f042bf28bcac44. [Reconciled master](../GO-GATEWAY-DESIGN.md) · [Implementation and non-regression gates](../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Validate schema, required secret references and approved route fields into complete immutable generation; keep secrets outside diagnostics.

## Existing behavior and boundary

Pinned Go configuration describes both preserving and stripping a route prefix. JSON-loaded omitted strip mode is a compatibility default distinct from an explicit false. Test existing base and prefixed/versioned route behavior independently on the exact candidate, and qualify scope and owner proof separately from forwarding. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/config/config.go#L161).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Absent strip flag follows pinned explicit legacy-derived behavior; invalid flag type causes candidate rejection, preserves working generation.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
