# MIGRATION SPECIFICATION

**Batch 063 implementation handoff reconciliation.** Split source opening inclusion and target forward activity explicitly; source identity and economic representation prevent duplicate effects. See [operation contracts](../../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 84\. Formal specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L2822) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Stage exact mapping and receipt coverage before fenced activation of one connection generation.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Missing receipt blocks cutover despite equal row counts.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns cross-version cutover and rollback.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:681` (`fn project(value: &Value, children: &[Field], type_name: &'static str) -> Value {`): The projection helper selects fields under a specified type name, separately from integration migration or persisted effects.

Revision 43 source observation at 2187ba166dcc (blob e499a649a9529c64ba03fe36e5fc99aa4cdd3b00): Migration specification is a design candidate rather than rollout evidence.
Proposed protected behavior: Verify all admitted scopes, IDs, exact balances and artifacts; partial equality is insufficient, never restore stale writer authority.

Reconciliation rule: Migration review records source schema and destination mapping edition with retained original record references; matching projected labels are not identity correspondence.

# Integration

```text
authorized source evidence and policy cut
   ↓
cross-version cutover and rollback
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

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Mock legacy records X and Y sharing one display label, only X with explicit mapping; show X mapped and Y unresolved rather than merging them.

Proposed acceptance IDs DX08, DX10, DX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]