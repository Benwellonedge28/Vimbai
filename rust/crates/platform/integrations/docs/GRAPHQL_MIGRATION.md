# GRAPHQL MIGRATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 91\. Specialized design documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3071) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Retain admitted schema, typed variable meaning and exact mutation/receipt parity; isolate old illustrative fixtures from authoritative views.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Sample response or mocked success does not qualify financial submission.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns replacement criteria for compatibility GraphQL.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 43 source observation at 2187ba166dcc (blob f43172707d0901436f98bcc59edde1962e5fbfb1): Legacy ignores filters and returns sample mutations.
Proposed protected behavior: Gate separately negotiated endpoint by feature plus verified contract; unknown/partial execution never masquerades as sample success.

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:9` (`//! * the filters (`account_type`, `is_active`, `status`, `severity`, `unread_only`, `limit`) are still accepted and still`): The pinned GraphQL comment identifies filters accepted but ignored by the legacy facade.

Reconciliation rule: A migration report retains original filter parameters and marks legacy coverage as not evaluated; do not interpret identical result sets as successful filtering.

# Integration

```text
authorized source evidence and policy cut
   ↓
replacement criteria for compatibility GraphQL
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

File-specific proposed acceptance (NotRun): Synthetic catalogue query with limit 1 receives the legacy sample array of 3. Report limit unsupported by baseline and returned count 3, not successful filtered count 1.

Proposed acceptance IDs DX07, DX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
