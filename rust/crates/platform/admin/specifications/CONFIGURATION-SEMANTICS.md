# Ownership

This file owns the configuration semantics Non-sensitive typed state conformance within Vimbai Platform Administration. Metadata distinguishes absent, explicit null, valid reference, invalid and unsupported; actual sensitive setting not read.

Source anchor: `ADMIN-DESIGN.md` line 2945, planned document `rust/crates/platform/admin/specifications/CONFIGURATION-SEMANTICS.md`. This document describes administrative metadata, reference relationships and read-side evidence only.

# Does not own

This file does not own actual administrative actions, grants, permission decisions, access-control enforcement, credentials, operational surveillance, deployment mechanisms, resource allocation, financial recognition, storage mutation or business transactions. Canonical owners retain all effect-producing behaviour; Admin cannot bypass mandatory Ledger, Security, Identity or tenant/Book boundaries.

# Invariants

- Metadata distinguishes absent, explicit null, valid reference, invalid and unsupported; actual sensitive setting not read.
- Preserve stable subject and evidence identities, scope references, exact revision, applicable time and source disposition. A displayed status, proposal or request does not establish an executed external effect.
- Missing and unknown remain distinct from invalid and confirmed; prior source evidence remains pinned, and no unrelated private record is required for the described projection.

# Integration

```text
Synthetic descriptor records and externally supplied statuses
    ↓
configuration semantics (Non-sensitive typed state conformance)
    ↓
Conformance evidence register
```

Accept typed, opaque, externally supplied reference records when applicable. Return only the non-sensitive typed state conformance with source edition, scope, status and completeness. No action or permission is issued.

# Scalability

No semantic limit is imposed on configuration semantics metadata record count or reference history size. Read by stable scope and edition, with bounded pages/continuations under configurable resource policy; partial review remains explicitly incomplete.

# Determinism

Pin source owner, reference edition, scope and effective cutoff. Use stable identity and revision ordering, not arrival sequence or display labels. Metadata distinguishes absent, explicit null, valid reference, invalid and unsupported; actual sensitive setting not read. The same pinned metadata therefore yields equivalent projection and unresolved findings.

# Resource safety

Future implementation uses Safe Rust. Retain only metadata necessary to the read-side purpose; stream referenced records with cancellable bounded work. Exhaustion reports incomplete scope rather than false completion. Do not read sensitive settings, personal details or financial records just to produce administrative descriptors.

# Errors

Report missing reference, incompatible scope or edition, unresolved outcome, inconsistent revisions, unavailable owner observation and incomplete review distinctly. For configuration semantics, retain the specific source record identity and disposition but avoid sensitive contents. An unknown external outcome is not inferred as failed, approved or committed.

# Serialization

Use explicit versioned metadata fields for stable subject identity, record kind, source owner, revision, scope, time, supplied status, evidence reference and completeness where applicable. Preserve opaque references verbatim; distinguish absent/null/unknown and unsupported versions. Do not serialize credentials or sensitive setting values in administrative evidence.

# Testing

Proposed fixture ADMIN138-9785 (NotRun): Absent, null and invalid fixture values remain separate. Compare expected metadata and actual record disposition against the invariant stated above. Repeat with input arrival order changed; the exact pinned result must be equivalent. An unavailable owner record yields incomplete, never fabricated evidence. No source execution or operational verification is claimed.
