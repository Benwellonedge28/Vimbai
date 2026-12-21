# CONCURRENCY

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 91\. Specialized design documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3059) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Use expected-state transitions, unique attempts and preserved original effect identity.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Late competing worker cannot overwrite a qualified decision.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns scoped connector workers and fenced cursors.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:53` (`pub fn graphql_request(payload: &Value) -> Result<Value, StoreError> {`): The integration request entry point returns result or error for a supplied request payload.

Revision 65 source observation at 2187ba166dcc (blob e4bc37ec06d42227ef14a7ed80b8f3e5e76378e0): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Native Safe Rust plus durable CAS, keep current lease generation and avoid network operations under locks.

Reconciliation rule: Concurrent read-result metadata preserves each request identity, input reference and observed result independently; equal responses must not collapse results for distinct request editions.

# Integration

```text
authorized scoped connector or event evidence
   ↓
scoped connector workers and fenced cursors
   ↓
qualified consumer or delivery boundary
```

# Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

# Determinism

Pin stable identity, effective policy, payload type, version and ordering.

# Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

# Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

# Testing

File-specific proposed acceptance (NotRun): Issue two synthetic read requests to a mock integration with separate IDs and same expected value; list both result references separately, including one unavailable outcome if injected.

Proposed acceptance IDs ECX04, ECX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]