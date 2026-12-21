# SCHEMA EVOLUTION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 84\. Formal specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L2815) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Store immutable schema with stable field IDs, explicit requiredness and incompatible-change class.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Reused display name cannot resurrect removed field.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns version negotiation and schema changes.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 43 source observation at 2187ba166dcc (blob 441f243c36c9c5b7b09411aea66f0a25a82da014): Dedicated schema-evolution specification exists.
Proposed protected behavior: Quarantine unsupported mandatory fields, preserve opaque optional extensions when compatible and replay with pinned previous mapping until explicit migration.

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:102` (`children: Vec<Field>,`): The existing parsed field model carries nested children alongside named arguments.

Reconciliation rule: Schema revisions must preserve the identity of selected named child fields when their types evolve; changed type cannot silently become a prior edition.

# Integration

```text
authorized source evidence and policy cut
   ↓
version negotiation and schema changes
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

File-specific proposed acceptance (NotRun): Fixture version 1 quantity is text, version 2 quantity typed unit count. Reader labels both editions, reports unresolved mapping without a declared conversion, and never substitutes zero.

Proposed acceptance IDs DX07, DX10, DX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
