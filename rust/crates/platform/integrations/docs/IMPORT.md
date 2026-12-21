# IMPORT

**Batch 072 implementation handoff reconciliation.** Version dialect and adapter bindings independently; retain lexemes and native row identities rather than inferring source completeness. See [operation contracts](../../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Freeze immutable source bytes, complete ranges and typed map revisions before preview; parsing does not admit records. See [operation contracts](../../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 91\. Specialized design documents](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L3030) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Stage original provenance with mapped typed values and qualify owner/target before activation.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Authorized ingest creates dataset, not accepted supplier invoice.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns import planning and staged admission.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:53` (`pub fn graphql_request(payload: &Value) -> Result<Value, StoreError> {`): The GraphQL module exposes a request handler returning a value result independently of a persisted import record.

Revision 43 source observation at 2187ba166dcc (blob 9465c92a9130d37da76f4d09626e24be0cd61859): Imports are documented separately from sample GraphQL and specific Banking import.
Proposed protected behavior: Negotiate schema and mode before admitting; reject or isolate row conflicts and never turn a partial load into a fully verified reconciliation.

Reconciliation rule: An observed response payload and declared import input identity remain separate from independent import review evidence and downstream record result.

# Integration

```text
authorized source evidence and policy cut
   ↓
import planning and staged admission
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

File-specific proposed acceptance (NotRun): Mock response R parsed as value and lacking an approved import record or persisted result; return observed response and import qualification unavailable.

Proposed acceptance IDs DX09, DX10, DX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]