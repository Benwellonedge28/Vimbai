# SCHEMA MAPPING

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 91\. Specialized design documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3014) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Validate assignment cardinality, typed absence and coverage before activation.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Two legacy fields mapping to one required field without priority refuses.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns source-to-target mapping and provenance.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 43 source observation at 2187ba166dcc (blob 0570dc803b7a4b0feff1695c9cc046ed8582fd27): Schema mapping is documented independently of JSON compatibility seam.
Proposed protected behavior: Bind record/field mapping to revision, typed currencies and units; preserve raw original and inability to map rather than coercing to zero.

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:79` (`project(&value, &field.children, type_name),`): The field answer projects a selected result through the requested child fields.

Reconciliation rule: Keep mapping provenance per field, distinguish removed/unrequested fields from unavailable selected source fields, and do not infer a value from absence.

# Integration

```text
authorized source evidence and policy cut
   ↓
source-to-target mapping and provenance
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

File-specific proposed acceptance (NotRun): Synthetic catalogue selects label and count; count missing while color unselected. Preserve label, count unknown, and do not add color to projection.

Proposed acceptance IDs DX07, DX10, DX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
