# Ownership

This file owns the abstract typed interface design for `provider_status` under `src/providers/provider_status.rs`. Exact owner architecture: `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1261. ProviderStatusObservation {provider_ref, edition_ref, reported_lifecycle_label, observed_health_ref?} records lifecycle separately from health.

# Does not own

No real identity data, credentials, authentication, identity proof, authority or legal decision, authorization, disclosure, financial operation, record mutation or live exchange is owned. Authoritative components remain responsible for their decisions and effects; the interface only describes fictional reference states.

# Invariants

- Registered description is not reachable, trusted or currently operational; missing health remains Unknown.
- Owner-reported states remain explicitly attributed and scope/edition-qualified; missing observations are not inferred.
- The interface is proposed; no execution evidence is established by this specification.

# Integration

```text
synthetic typed descriptor and owner-attributed observation
    ↓
provider_status reference-state interface
    ↓
documentary evidence consumer
```

The interface carries observation metadata only, with no effect-producing calls or live transport.

# Scalability

No semantic limit is imposed on the number of `provider_status` descriptors or independently scoped observations. Physical execution resources remain governed by the owning components.

# Determinism

Identical synthetic inputs, edition scopes and declared owner observations map to the same documentary representation. Missing, Unknown, reported negative and reported favorable states remain distinct; unrelated editions or owners cannot be normalized into equality.

# Resource safety

Use invented inert reference labels only; no real identity records, identifiers, credential material, network endpoints, content, telemetry or protected data are accessed. No authorization or mutation operation is described.

# Errors

Unattributed owner outcome, edition mismatch, or a missing reference returns an unresolved descriptive state. Owner-reported rejection/failure remains attributable and does not equal an interface failure or an inferred decision.

# Serialization

The proposed abstract typed fields specified in Ownership are descriptive only. Encode declared state and source edition explicitly in synthetic fixture metadata, retaining absent versus Unknown and reported result. No storage or wire schema or actual evidence payload is defined.

# Testing

Proposed synthetic case `ID141-10819` — NotRun: Mock P1 Registered and health Unknown; P2 also Registered but owner reports Degraded. Health must remain separate. Acceptance concerns scope, typed references and owner-observation state semantics only, not execution of real identity, authentication or authority behavior.
