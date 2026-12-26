# Ownership

This file owns the abstract typed interface design for `conflicting_assertions` under `src/identity_exchange/reconciliation/conflicting_assertions.rs`. Exact owner architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1160. ConflictDescription {exchange_ref, assertion_ref_a, assertion_ref_b, scope_ref, reported_resolution_state} records attributed disagreement without resolving it.

# Does not own

No real identity data, credentials, authentication, identity proof, authority or legal decision, authorization, disclosure, financial operation, record mutation or live exchange is owned. Authoritative components remain responsible for their decisions and effects; the interface only describes fictional reference states.

# Invariants

- Claim refs and editions remain visible and no selection, merge or authority decision is implied; Open and OwnerReportedResolved are distinct.
- Owner-reported states remain explicitly attributed and scope/edition-qualified; missing observations are not inferred.
- The interface is proposed; no execution evidence is established by this specification.

# Integration

```text
synthetic typed descriptor and owner-attributed observation
    ↓
conflicting_assertions reference-state interface
    ↓
documentary evidence consumer
```

The interface carries observation metadata only, with no effect-producing calls or live transport.

# Scalability

No semantic limit is imposed on the number of `conflicting_assertions` descriptors or independently scoped observations. Physical execution resources remain governed by the owning components.

# Determinism

Identical synthetic inputs, edition scopes and declared owner observations map to the same documentary representation. Missing, Unknown, reported negative and reported favorable states remain distinct; unrelated editions or owners cannot be normalized into equality.

# Resource safety

Use invented inert reference labels only; no real identity records, identifiers, credential material, network endpoints, content, telemetry or protected data are accessed. No authorization or mutation operation is described.

# Errors

Unattributed owner outcome, edition mismatch, or a missing reference returns an unresolved descriptive state. Owner-reported rejection/failure remains attributable and does not equal an interface failure or an inferred decision.

# Serialization

The proposed abstract typed fields specified in Ownership are descriptive only. Encode declared state and source edition explicitly in synthetic fixture metadata, retaining absent versus Unknown and reported result. No storage or wire schema or actual evidence payload is defined.

# Testing

Proposed synthetic case `ID141-7717` — NotRun: Mock assertions A1 and A2 name different scope-editions; conflict state Open persists even when both have identical titles. Acceptance concerns scope, typed references and owner-observation state semantics only, not execution of real identity, authentication or authority behavior.

## Candidate 146: pending documentary reference clarification

This appendix proposes narrow reference-description extensions for owner adoption. Existing contracts and limits of authority remain authoritative; no implementation, active policy, authorization, actual data processing, or live operation is introduced. All examples are invented metadata. Preserve predecessor bytes and existing test statuses. Reference-field names are illustrative only; no wire schema or storage mechanism is defined.

**Legacy capability:** `rust/crates/domains/identity/src/federation/reconciliation/authority_precedence.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4335`).

Allow a conflict to cite an externally supplied applicable precedence rule reference, its edition, scope and owner-reported outcome as evidence. Do not add a precedence algorithm or universal issuer ranking; conflicting claims and their editions remain visible if no applicable rule outcome is available.

Fixture A146-R05: two assertion refs share title T with conflicting scoped observations; rule R applies to a different scope. Expected: disagreement remains Open and no precedence result is inferred from the label. **NotRun**; documentary oracle, not runtime evidence.
