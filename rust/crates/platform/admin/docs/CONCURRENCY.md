# Ownership

This file owns the concurrency Concurrent observation projection within Vimbai Platform Administration. Distinct request IDs remain separate; same identity with differing revision yields conflict metadata, not automatic write resolution.

Source anchor: `ADMIN-DESIGN.md` line 3381, planned document `rust/crates/platform/admin/docs/CONCURRENCY.md`. This document describes administrative metadata, reference relationships and read-side evidence only.

# Does not own

This file does not own actual administrative actions, grants, permission decisions, access-control enforcement, credentials, operational surveillance, deployment mechanisms, resource allocation, financial recognition, storage mutation or business transactions. Canonical owners retain all effect-producing behaviour; Admin cannot bypass mandatory Ledger, Security, Identity or tenant/Book boundaries.

# Invariants

- Distinct request IDs remain separate; same identity with differing revision yields conflict metadata, not automatic write resolution.
- Preserve stable subject and evidence identities, scope references, exact revision, applicable time and source disposition. A displayed status, proposal or request does not establish an executed external effect.
- Missing and unknown remain distinct from invalid and confirmed; prior source evidence remains pinned, and no unrelated private record is required for the described projection.

# Integration

```text
Versioned administrative descriptors and canonical owner result references
    ↓
concurrency (Concurrent observation projection)
    ↓
Administrative design review and scoped read projection
```

Accept typed, opaque, externally supplied reference records when applicable. Return only the concurrent observation projection with source edition, scope, status and completeness. No action or permission is issued.

# Scalability

No semantic limit is imposed on concurrency metadata record count or reference history size. Read by stable scope and edition, with bounded pages/continuations under configurable resource policy; partial review remains explicitly incomplete.

# Determinism

Pin source owner, reference edition, scope and effective cutoff. Use stable identity and revision ordering, not arrival sequence or display labels. Distinct request IDs remain separate; same identity with differing revision yields conflict metadata, not automatic write resolution. The same pinned metadata therefore yields equivalent projection and unresolved findings.

# Resource safety

Future implementation uses Safe Rust. Retain only metadata necessary to the read-side purpose; stream referenced records with cancellable bounded work. Exhaustion reports incomplete scope rather than false completion. Do not read sensitive settings, personal details or financial records just to produce administrative descriptors.

# Errors

Report missing reference, incompatible scope or edition, unresolved outcome, inconsistent revisions, unavailable owner observation and incomplete review distinctly. For concurrency, retain the specific source record identity and disposition but avoid sensitive contents. An unknown external outcome is not inferred as failed, approved or committed.

# Serialization

Use explicit versioned metadata fields for stable subject identity, record kind, source owner, revision, scope, time, supplied status, evidence reference and completeness where applicable. Preserve opaque references verbatim; distinguish absent/null/unknown and unsupported versions. Do not serialize credentials or sensitive setting values in administrative evidence.

# Testing

Proposed fixture ADMIN138-9626 (NotRun): Two overlapping changes to same record with different proposed revisions remain distinguishable. Compare expected metadata and actual record disposition against the invariant stated above. Repeat with input arrival order changed; the exact pinned result must be equivalent. An unavailable owner record yields incomplete, never fabricated evidence. No source execution or operational verification is claimed.
