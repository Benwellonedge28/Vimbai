# ACCESS CONTROL INTEGRATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 91\. Specialized design documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3037) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Authorize discovery, configuration, invocation and inspection independently.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Inspect right cannot open delivery route.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/integrations/docs/ACCESS_CONTROL_INTEGRATION.md:8](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/docs/ACCESS_CONTROL_INTEGRATION.md#L8).

Observed source: Pinned owner narrative establishes independent operation-review boundaries.

Required boundary: Original integration record identity, exact connection/configuration edition and opaque supplied review/result descriptor remain independent; read-only interface cannot authenticate, authorize, connect or disclose protected owner records.

**File-specific proposed acceptance (NotRun):** Two dummy integration review descriptors share action label but distinct original operation/edition IDs and one missing supplied review pointer. Catalogue preserves statuses without network or granting rights.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns same-scope connector actions.

## Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

## Invariants

Revision 65 source observation at 2187ba166dcc (blob bdca927c485db81092515b19e2cff07612268170): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Check Book/tenant and current grant before provider read, after reconnect and before any disclosure.

## Integration

```text
authorized scoped connector or event evidence
   ↓
same-scope connector actions
   ↓
qualified consumer or delivery boundary
```

## Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

## Determinism

Pin stable identity, effective policy, payload type, version and ordering.

## Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

## Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

## Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

## Testing

Proposed acceptance IDs ECX08, ECX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
