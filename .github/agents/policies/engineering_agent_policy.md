# Ownership

This file owns the proposed repository-governance decision and evidence interface for **engineering agent policy**, at the exact planned owner-local path `.github/agents/policies/engineering_agent_policy.md`. **Status: Proposed; owner approval required before treating the rule as adopted or active.** This is a design recommendation, not a current operational policy, implementation or authorization. The exact master entry is [GitHub design](../../GITHUB-DESIGN.md#L1091); supporting master provisions: §37 (L1129), §38 (L1155), §39 (L1181). Preserve the [root engineering constitution](../../../AGENTS.md), the authoritative roadmap and reviewed architectural decisions. Existing related owner-local contract: [`.github/agents/AGENTS-CONTRACT.md`](../AGENTS-CONTRACT.md), verified SHA-256 `b9e4e6d918340fb4e6ad47531541526d9b3101270cfaa24e01278489e2edeb52` from the composed preview.

Proposed decision: All engineering agents work under the same approved repository constitution, explicit bounded scope and review obligations as human contributors. Agent output is a proposal until independent evidence and approved integration; no automatic self-approval.

# Does not own

This file does not own actual GitHub setting changes, provider operations, access grants, external communications, repository ownership transfer, legal determinations, release/deployment authority or financial permissions. It does not create a competing repository constitution or modify the rights of a person. The repository owner and applicable independent authorities supply material approval and observed results; the canonical related contract retains its own distinct role.

# Invariants

- All engineering agents work under the same approved repository constitution, explicit bounded scope and review obligations as human contributors. Agent output is a proposal until independent evidence and approved integration; no automatic self-approval.
- A proposed rule, reviewed rule, actual provider observation and independently verified outcome are distinct. No draft or unknown result constitutes adoption or successful operation.
- Scope, identity, source revision, approval and outcome references remain exact; preserve historical evidence append-only, recording a superseding result instead of silently mutating prior evidence.
- The specific proposed synthetic observation is: Synthetic assignment A allows design-only work. Submitted code artifact exceeds A and remains unqualified; doc artifact within scope may proceed to review without claiming implementation.

# Integration

```text
approved owner decision reference, pinned source revision and synthetic scoped observation
    ↓
engineering agent policy proposed governance decision/evidence interface
    ↓
authoritative governance owner / independent reviewer (no operational side effect)
```

Role-specific conceptual input and evidence fields: Assigned principal, explicit allowed operations, pinned source commit, acceptance criteria and applicable governance version. Use the existing engineering sources of authority and canonical evidence owner; do not manufacture actual approval, security decisions or provider outcomes.

# Scalability

No semantic limit is imposed on legitimate separately scoped engineering agent policy records. Use bounded work and explicit incompleteness with stable continuation. No record may be dropped silently to make a review appear complete; actual operational resource limits are authorized independently.

# Determinism

Given the same pinned rule revision, exact scoped identities, qualified owner result and synthetic fixture, the logical disposition remains the same. Preserve semantic ordering and distinguish a missing owner approval, explicit refusal and observed result. Changed source, rule or candidate evidence requires requalification.

# Resource safety

Future implementations must preserve applicable Safe Rust and repository authority boundaries. Synthetic test fixtures only; no secret values, production data, live provider actions or actual credentials are required. Bound memory and work, release resources on cancellation and retain an explicit partial or unresolved state. No actual grant, notification, recovery, publication or branch action occurs here.

# Errors

Distinguish malformed evidence, unknown authority, incompatible revision, scope mismatch, expiry or revocation, conflicting observations, missing review and incomplete work. Return the original affected identifiers and unresolved/Blocked disposition; do not silently widen authorization or replace an unknown outcome with success.

# Serialization

Version the logical metadata and preserve the role-specific fields above, including exact owner decision and source identities, revision, expiry where relevant, completeness, result and evidence references. Do not serialize private credentials, financial records or protected payload bodies. Preserve original evidence and distinguish absent, unknown, explicit negative and confirmed positive outcomes.

# Testing

**Proposed; NotRun.** GOV146-agents-policies-engineering-agent-policy: Synthetic assignment A allows design-only work. Submitted code artifact exceeds A and remains unqualified; doc artifact within scope may proceed to review without claiming implementation. Repeat the identical pinned synthetic fixture and vary the affected evidence reference to confirm that changed or missing approval cannot be promoted to actual authorization. This tests documentary expectations only. An owner decision and subsequent applicable verification are required before any policy is considered active; no runtime, provider or real governance acceptance is claimed.
