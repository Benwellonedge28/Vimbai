> **Do not create this Rust file.** It comes from the earlier identity design. [`verification/requirements/requirement_set.rs`](requirement_set.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the abstract typed interface design for `requirement` under `src/verification/requirements/requirement.rs`. Exact owner architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3870. VerificationRequirementDescriptor {requirement_ref, edition, claim_kind_scope, expected_evidence_kind_ref} describes a requirement label and scope only.

# Does not own

No real identity data, credentials, authentication, identity proof, authority or legal decision, authorization, disclosure, financial operation, record mutation or live exchange is owned. Authoritative components remain responsible for their decisions and effects; the interface only describes fictional reference states.

# Invariants

- Requirement definitions do not imply applicability, satisfiability or actual approval; these remain separate owner observations.
- Owner-reported states remain explicitly attributed and scope/edition-qualified; missing observations are not inferred.
- The interface is proposed; no execution evidence is established by this specification.

# Integration

```text
synthetic typed descriptor and owner-attributed observation
    ↓
requirement reference-state interface
    ↓
documentary evidence consumer
```

The interface carries observation metadata only, with no effect-producing calls or live transport.

# Scalability

No semantic limit is imposed on the number of `requirement` descriptors or independently scoped observations. Physical execution resources remain governed by the owning components.

# Determinism

Identical synthetic inputs, edition scopes and declared owner observations map to the same documentary representation. Missing, Unknown, reported negative and reported favorable states remain distinct; unrelated editions or owners cannot be normalized into equality.

# Resource safety

Use invented inert reference labels only; no real identity records, identifiers, credential material, network endpoints, content, telemetry or protected data are accessed. No authorization or mutation operation is described.

# Errors

Unattributed owner outcome, edition mismatch, or a missing reference returns an unresolved descriptive state. Owner-reported rejection/failure remains attributable and does not equal an interface failure or an inferred decision.

# Serialization

The proposed abstract typed fields specified in Ownership are descriptive only. Encode declared state and source edition explicitly in synthetic fixture metadata, retaining absent versus Unknown and reported result. No storage or wire schema or actual evidence payload is defined.

# Testing

Proposed synthetic case `ID141-8275` — NotRun: Mock requirement Q1-v1 applies to Kind-A; Q1-v2 Kind-B; results are not interchangeable across editions. Acceptance concerns scope, typed references and owner-observation state semantics only, not execution of real identity, authentication or authority behavior.
