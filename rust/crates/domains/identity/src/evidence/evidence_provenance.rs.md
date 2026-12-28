> **Do not create this Rust file.** It comes from the earlier identity design. [`foundation/provenance.rs`](../foundation/provenance.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the abstract typed design of `evidence_provenance` at `src/evidence/evidence_provenance.rs`, based on `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3761. EvidenceProvenanceRef comprises evidence revision, opaque source owner and acquisition description reference. Result is Attributed or Unattributed, without fetching content.

# Does not own

The authoritative component retains actual decisions and outcomes. This module has no credentials, identity data, legal decisions, data movement, grants, operational mechanisms, or ability to execute or mutate a record; it does not replace Security, Access Control, Database, Documents, Multimodal or Events.

# Invariants

- Evidence source attribution must survive edition changes as historical attribution; a different source must not silently replace it.
- Owner-attributed observation and a proposed interface description are separate.
- Type labels do not replace the owning contract or imply implemented behavior.

# Integration

```text
synthetic typed owner-observation references
    ↓
evidence_provenance abstract record interface
    ↓
documentary and design-verification consumer
```

The interface exposes descriptive record metadata and explicit observation states only. No effect-producing call is defined.

# Scalability

No semantic limit is imposed on the number of typed `evidence_provenance` reference entries. Any actual processing budgets remain with the authoritative owning components; these examples operate on invented descriptors.

# Determinism

For identical opaque reference kinds, editions and reported observations, the result description is identical. Unknown, missing, negative and positive owner observations must remain distinct, and scope differences may not be resolved by display labels.

# Resource safety

Use only synthetic opaque reference labels, with no actual data, credentials, network endpoints, personal attributes or operational state. This design neither performs proof processing nor requests mutation or external communication.

# Errors

Missing scope, absent owner attribution and mismatched editions yield a separate unresolved-description state. An upstream denied or failed outcome remains attributed to that owner; this interface neither issues a decision nor changes an observation.

# Serialization

Illustrative typed fields are precisely the reference, edition, kind and reported-state fields described in Ownership. Retain explicit Unknown distinct from missing and an owner-reported negative state. This document does not establish a wire format or serialize credentials or actual evidence.

# Testing

Proposed synthetic case `ID140B-7556` — NotRun: Fictional records for E1-v1 specify sources S1 and S2 respectively; comparison identifies different provenance, even if content label matches. Test uses inert typed descriptors only; no runtime behavior, policy or authority result has been executed.
