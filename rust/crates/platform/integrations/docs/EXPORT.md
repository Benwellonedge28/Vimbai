# EXPORT

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 91\. Specialized design documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3031) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Pin permitted read scope and artifact identity; generation and third-party release need separate grants.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Creating a local archive sends nothing externally.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns external audience-filtered export.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:681` (`fn project(value: &Value, children: &[Field], type_name: &'static str) -> Value {`): The integration module declares a projection helper producing selected output fields from a supplied value.

Revision 65 source observation at 2187ba166dcc (blob 19a1ccc396f195e0875980c7350f5f5475c734c2): The pinned design gives this subject its own component contract.

Proposed qualified behavior: Bind bytes/content origin and approved audience at final fence and preserve partial/unknown dispositions.

Revision 43 source observation at 2187ba166dcc (blob 19a1ccc396f195e0875980c7350f5f5475c734c2): Export design exists, separate from package and provider execution contracts.
Proposed protected behavior: Begin from an explicitly scoped projection; omit restricted bytes, metadata and links; sign permitted manifest and verify current export rights at release.

Reconciliation rule: Retain projection type and output schema references separately from independently observed export artifact bytes and delivery outcome.

# Integration

```text
authorized source evidence and policy cut
   ↓
external audience-filtered export
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible documents, frames or scoped records. Apply explicit decoded-byte, processing and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Mock a projected response with declared type and no exported artifact or receipt; show projection result but export and delivery remain unverified.

Proposed acceptance IDs ECX05, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX05, DX12, DX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]