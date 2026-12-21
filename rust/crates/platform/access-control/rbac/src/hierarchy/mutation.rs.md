# Ownership

Pending owner review for `rust/crates/platform/access-control/rbac/src/hierarchy/mutation.rs.md`.
This proposal owns only the design of an inert administrative review record for an independently supplied hierarchy-change assessment. The pinned Access Control master, lines 552–568, names the hierarchy mutation module and requires complete affected-graph validation. The original archive's IA74-08 concerns conflicting hierarchy changes. Neither the original authority mutation contract nor the current governing authority is changed by this proposal.

# Does not own

Authentication, permission issuance, approval authority, hierarchy state mutation, actual role assignment, credentials, protected actions, operational execution, or a procedure for implementing authorization. The authoritative owner must separately review the original mutation design and its implementation acceptance.

# Invariants

A review record references an opaque graph revision and independently issued assessment, preserving conflict, incomplete, unknown and independently reviewed states. It never grants authority, changes graph state, or turns absent review evidence into approval. A review label is not an actual hierarchy effect.

# Integration

```text
Independently supplied synthetic scoped assessment references
    ↓
Inert review record proposal
    ↓
Authoritative owner review
```

# Scalability

No semantic limit is imposed on review references; configured report budgets must preserve explicit incomplete status and scope.

# Determinism

Identical opaque input references, revisions and reported independent assessment status yield identical administrative review descriptors.

# Resource safety

Safe Rust contract only; no live authorization systems, protected graph contents, secrets, service calls or mutations.

# Errors

Distinguish malformed, missing, stale and unknown review observations without inferring approval or actual state effects.

# Serialization

Version scoped review reference, source revision, opaque independent assessment reference, disposition and completeness. No credential, protected graph content or role assignment payload.

# Testing

**Proposed review case (NotRun):** Toy administrative review observations Q1 and Q2 refer to the same original revision, with Q1 independently marked reviewed and Q2 reporting a conflict. Assert the read-only record retains both distinct references and the conflict indication, does not interpret either as a grant, and does not cause an effect. This case does not satisfy archived IA74-08 mutation acceptance. Original path remains held until the owner separately reviews its substantive obligation.


Original archived SHA-256 b10ffac95caa475ced5097628fc6bc9489fb6022deede034b2c49ee4a015ca06. Historical acceptance IA74-08 (NotRun).
