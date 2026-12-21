# IDEMPOTENCY SPECIFICATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 84\. Formal specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L2818) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Bind original operation key to scope, action, target and exact input digest.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Changed bytes with same key conflict before any repeated effect.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [INTEGRATIONS-DESIGN.md](../INTEGRATIONS-DESIGN.md) line 2818. The pinned integrations master lists a dedicated identity specification separate from receipt and reconciliation specifications.

Required invariant: Exact original request identity and content revision are independent from observed owner outcome; mismatched revision must not be merged as equivalent.

Proposed acceptance (NotRun): Two synthetic catalogue observations share request X but different content editions. Record conflict, preserve first observation, do not assert an owner result.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns identity and effect replay rules.

#### Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

#### Invariants

Revision 43 source observation at 2187ba166dcc (blob 5e09c7ef5e133fa19d9d8156b03a4292da8c34e1): Idempotency spec is distinct from the sample GraphQL implementation.
Proposed protected behavior: Use framed keys across imports, upload chunks and external effects. Changed bytes conflict; exact replay returns authorized prior result.

#### Integration

```text
authorized source evidence and policy cut
   ↓
identity and effect replay rules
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

Proposed acceptance IDs DX03, DX09, DX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
