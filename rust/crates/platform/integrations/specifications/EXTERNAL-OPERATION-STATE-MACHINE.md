# EXTERNAL OPERATION STATE MACHINE

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 84\. Formal specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L2817) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Separate predispatch refusal, submitted observation, verified terminal and execution unknown; fence observation by original identity.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Lost post-submit response remains unresolved until positive owner proof or definite refusal evidence.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INTEGRATIONS-DESIGN.md](../INTEGRATIONS-DESIGN.md) line 2817. The pinned master names this formal specification; existing narrative differentiates refusal, submitted observation and unknown outcomes.

Required invariant: Represent proposed intent, observed submission and independent owner result as distinct states; review a missing result without converting it to terminal refusal.

Proposed acceptance (NotRun): Synthetic request X has observed provider acknowledgment and no owner outcome. Report acknowledged and effect unknown, retaining identity.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns external dispatch lifecycle and unknown outcome.

#### Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

#### Invariants

Revision 43 source observation at 2187ba166dcc (blob d25581f9f67d89b13c70fd2a2d30c93d514da02a): Existing state machine separates refusal, observed and unknown outcomes.
Proposed protected behavior: Pin request identity/digest and provider version; timeout after possible dispatch is Unknown until positive evidence or authoritative refusal.

#### Integration

```text
authorized source evidence and policy cut
   ↓
external dispatch lifecycle and unknown outcome
   ↓
authorized scoped readers and projections
```

#### Scalability

No semantic limit is imposed on eligible documents, frames or scoped records. Apply explicit decoded-byte, processing and privacy budgets.

#### Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

#### Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

#### Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

#### Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

#### Testing

Proposed acceptance IDs DX11, DX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
