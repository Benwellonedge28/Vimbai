# Ownership

This file owns the proposed repository-governance decision and evidence interface for **claim policy**, at the exact planned owner-local path `.github/contributions/work_claims/claim_policy.md`. **Status: Proposed; owner approval required before treating the rule as adopted or active.** This is a design recommendation, not a current operational policy, implementation or authorization. The exact master entry is [GitHub design](../../GITHUB-DESIGN.md#L886); supporting master provisions: §28 (L902), §29 (L926), §40 (L1203). Preserve the [root engineering constitution](../../../AGENTS.md), the authoritative roadmap and reviewed architectural decisions. Existing related owner-local contract: [`.github/agents/coordination/work_claims.md`](../../agents/coordination/work_claims.md), verified SHA-256 `d3b652e31e38807815148843cf3216e17b4de021dcda8f02b3073b4677c79b4e` from the composed preview.

Proposed decision: Claims record bounded work coordination, not code ownership, merge authority or runtime locks. Permit parallel disjoint scopes; overlapping claims require reconciliation before mutation. Expired or abandoned claims are reviewed and never silently become another contributor's approval. Preserve the authorized draft pull request as the authoritative work claim; an unavailable write capability is recorded as unavailable, never as a successful claim (root AGENTS.md L246–270).

# Does not own

This file does not own actual GitHub setting changes, provider operations, access grants, external communications, repository ownership transfer, legal determinations, release/deployment authority or financial permissions. It does not create a competing repository constitution or modify the rights of a person. The repository owner and applicable independent authorities supply material approval and observed results; the canonical related contract retains its own distinct role.

# Invariants

- Claims record bounded work coordination, not code ownership, merge authority or runtime locks. Permit parallel disjoint scopes; overlapping claims require reconciliation before mutation. Expired or abandoned claims are reviewed and never silently become another contributor's approval. Preserve the authorized draft pull request as the authoritative work claim; an unavailable write capability is recorded as unavailable, never as a successful claim (root AGENTS.md L246–270).
- A proposed rule, reviewed rule, actual provider observation and independently verified outcome are distinct. No draft or unknown result constitutes adoption or successful operation.
- Scope, identity, source revision, approval and outcome references remain exact; preserve historical evidence append-only, recording a superseding result instead of silently mutating prior evidence.
- The specific proposed synthetic observation is: Claim A covers docs folder X; claim B overlaps X without reconciliation. Mark conflict; unrelated Y remains independently eligible.

# Integration

```text
approved owner decision reference, pinned source revision and synthetic scoped observation
    ↓
claim policy proposed governance decision/evidence interface
    ↓
authoritative governance owner / independent reviewer (no operational side effect)
```

Role-specific conceptual input and evidence fields: Claim ID, approved scope, principal, dependencies, source revision, validity and conflict result. Use the existing engineering sources of authority and canonical evidence owner; do not manufacture actual approval, security decisions or provider outcomes.

# Scalability

No semantic limit is imposed on legitimate separately scoped claim policy records. Use bounded work and explicit incompleteness with stable continuation. No record may be dropped silently to make a review appear complete; actual operational resource limits are authorized independently.

# Determinism

Given the same pinned rule revision, exact scoped identities, qualified owner result and synthetic fixture, the logical disposition remains the same. Preserve semantic ordering and distinguish a missing owner approval, explicit refusal and observed result. Changed source, rule or candidate evidence requires requalification.

# Resource safety

Future implementations must preserve applicable Safe Rust and repository authority boundaries. Synthetic test fixtures only; no secret values, production data, live provider actions or actual credentials are required. Bound memory and work, release resources on cancellation and retain an explicit partial or unresolved state. No actual grant, notification, recovery, publication or branch action occurs here.

# Errors

Distinguish malformed evidence, unknown authority, incompatible revision, scope mismatch, expiry or revocation, conflicting observations, missing review and incomplete work. Return the original affected identifiers and unresolved/Blocked disposition; do not silently widen authorization or replace an unknown outcome with success.

# Serialization

Version the logical metadata and preserve the role-specific fields above, including exact owner decision and source identities, revision, expiry where relevant, completeness, result and evidence references. Do not serialize private credentials, financial records or protected payload bodies. Preserve original evidence and distinguish absent, unknown, explicit negative and confirmed positive outcomes.

# Testing

**Proposed; NotRun.** GOV146-contributions-work-claims-claim-policy: Claim A covers docs folder X; claim B overlaps X without reconciliation. Mark conflict; unrelated Y remains independently eligible. Repeat the identical pinned synthetic fixture and vary the affected evidence reference to confirm that changed or missing approval cannot be promoted to actual authorization. This tests documentary expectations only. An owner decision and subsequent applicable verification are required before any policy is considered active; no runtime, provider or real governance acceptance is claimed.
