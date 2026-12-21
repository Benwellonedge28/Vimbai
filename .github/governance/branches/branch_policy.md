# Ownership

This file owns the proposed repository-governance decision and evidence interface for **branch policy**, at the exact planned owner-local path `.github/governance/branches/branch_policy.md`. **Status: Proposed; owner approval required before treating the rule as adopted or active.** This is a design recommendation, not a current operational policy, implementation or authorization. The exact master entry is [GitHub design](../../GITHUB-DESIGN.md#L670); supporting master provisions: §24 (L811), §25 (L827). Preserve the [root engineering constitution](../../../AGENTS.md), the authoritative roadmap and reviewed architectural decisions. Existing related owner-local contract: [`.github/governance/branches/lifecycle.md`](lifecycle.md), verified SHA-256 `041deac5454ff80fe142e9f724066c058b569fc3b98d07ea8c623bdd71314e89` from the composed preview.

Proposed decision: Protect main integration through PR/review/evidence, preserve existing supported branch triggers and check names, allow isolated feature/fix/design/agent branches, reconcile actual inventory before imposing conventions. Branch metadata never authorizes merge or deletes history.

# Does not own

This file does not own actual GitHub setting changes, provider operations, access grants, external communications, repository ownership transfer, legal determinations, release/deployment authority or financial permissions. It does not create a competing repository constitution or modify the rights of a person. The repository owner and applicable independent authorities supply material approval and observed results; the canonical related contract retains its own distinct role.

# Invariants

- Protect main integration through PR/review/evidence, preserve existing supported branch triggers and check names, allow isolated feature/fix/design/agent branches, reconcile actual inventory before imposing conventions. Branch metadata never authorizes merge or deletes history.
- A proposed rule, reviewed rule, actual provider observation and independently verified outcome are distinct. No draft or unknown result constitutes adoption or successful operation.
- Scope, identity, source revision, approval and outcome references remain exact; preserve historical evidence append-only, recording a superseding result instead of silently mutating prior evidence.
- The specific proposed synthetic observation is: Synthetic approved docs branch B has proposed patch, but main candidate changed since review. Keep branch evidence; no merge eligibility implied.

# Integration

```text
approved owner decision reference, pinned source revision and synthetic scoped observation
    ↓
branch policy proposed governance decision/evidence interface
    ↓
authoritative governance owner / independent reviewer (no operational side effect)
```

Role-specific conceptual input and evidence fields: Branch identity, observed repository inventory, purpose, protected status, source ref, applicable lifecycle/review policy. Use the existing engineering sources of authority and canonical evidence owner; do not manufacture actual approval, security decisions or provider outcomes.

# Scalability

No semantic limit is imposed on legitimate separately scoped branch policy records. Use bounded work and explicit incompleteness with stable continuation. No record may be dropped silently to make a review appear complete; actual operational resource limits are authorized independently.

# Determinism

Given the same pinned rule revision, exact scoped identities, qualified owner result and synthetic fixture, the logical disposition remains the same. Preserve semantic ordering and distinguish a missing owner approval, explicit refusal and observed result. Changed source, rule or candidate evidence requires requalification.

# Resource safety

Future implementations must preserve applicable Safe Rust and repository authority boundaries. Synthetic test fixtures only; no secret values, production data, live provider actions or actual credentials are required. Bound memory and work, release resources on cancellation and retain an explicit partial or unresolved state. No actual grant, notification, recovery, publication or branch action occurs here.

# Errors

Distinguish malformed evidence, unknown authority, incompatible revision, scope mismatch, expiry or revocation, conflicting observations, missing review and incomplete work. Return the original affected identifiers and unresolved/Blocked disposition; do not silently widen authorization or replace an unknown outcome with success.

# Serialization

Version the logical metadata and preserve the role-specific fields above, including exact owner decision and source identities, revision, expiry where relevant, completeness, result and evidence references. Do not serialize private credentials, financial records or protected payload bodies. Preserve original evidence and distinguish absent, unknown, explicit negative and confirmed positive outcomes.

# Testing

**Proposed; NotRun.** GOV146-governance-branches-branch-policy: Synthetic approved docs branch B has proposed patch, but main candidate changed since review. Keep branch evidence; no merge eligibility implied. Repeat the identical pinned synthetic fixture and vary the affected evidence reference to confirm that changed or missing approval cannot be promoted to actual authorization. This tests documentary expectations only. An owner decision and subsequent applicable verification are required before any policy is considered active; no runtime, provider or real governance acceptance is claimed.
