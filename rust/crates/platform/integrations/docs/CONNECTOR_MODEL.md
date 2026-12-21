# CONNECTOR MODEL

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 91\. Specialized design documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3001) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Bind immutable descriptor to schema, effect class and typed result contract.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Changed write semantics requires a new descriptor version even if endpoint unchanged.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns typed connectors and observation owner effects.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Observed pinned source `rust/crates/platform/integrations/src/lib.rs:7` (`pub mod graphql;`): The integration package exposes a distinct GraphQL module under its public facade.

Revision 65 source observation at 2187ba166dcc (blob 7246eebae5b420cb7bc4e70576127431e60e2ea6): The pinned design gives this subject its own component contract.
Proposed qualified behavior: One descriptor per provider profile, original source provenance and no shared default credentials or financial writes.

Reconciliation rule: Keep registered protocol module identity independent of provider connector identity and declared provider edition; same module label cannot merge connectors.

# Integration

```text
authorized scoped connector or event evidence
   ↓
typed connectors and observation owner effects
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

File-specific proposed acceptance (NotRun): Mock connectors C1 and C2 registered under GraphQL with distinct provider references; preserve both and no assumed availability.

Proposed acceptance IDs ECX08, ECX09, ECX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]