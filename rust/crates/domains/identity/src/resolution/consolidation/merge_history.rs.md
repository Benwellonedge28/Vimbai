> **Do not create this Rust file.** It comes from the earlier identity design. [`resolution/consolidation/reference_preservation.rs`](reference_preservation.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the abstract typed design of `merge_history` at `src/resolution/consolidation/merge_history.rs`, based on `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4175. MergeHistoryReference describes prior and successor opaque economic reference editions with reported history status; no identity merge path is executed.

# Does not own

The authoritative component retains actual decisions and outcomes. This module has no credentials, identity data, legal decisions, data movement, grants, operational mechanisms, or ability to execute or mutate a record; it does not replace Security, Access Control, Database, Documents, Multimodal or Events.

# Invariants

- Historical references remain addressable; a proposed merge cannot collapse distinct records on matching labels.
- Owner-attributed observation and a proposed interface description are separate.
- Type labels do not replace the owning contract or imply implemented behavior.

# Integration

```text
synthetic typed owner-observation references
    ↓
merge_history abstract record interface
    ↓
documentary and design-verification consumer
```

The interface exposes descriptive record metadata and explicit observation states only. No effect-producing call is defined.

# Scalability

No semantic limit is imposed on the number of typed `merge_history` reference entries. Any actual processing budgets remain with the authoritative owning components; these examples operate on invented descriptors.

# Determinism

For identical opaque reference kinds, editions and reported observations, the result description is identical. Unknown, missing, negative and positive owner observations must remain distinct, and scope differences may not be resolved by display labels.

# Resource safety

Use only synthetic opaque reference labels, with no actual data, credentials, network endpoints, personal attributes or operational state. This design neither performs proof processing nor requests mutation or external communication.

# Errors

Missing scope, absent owner attribution and mismatched editions yield a separate unresolved-description state. An upstream denied or failed outcome remains attributed to that owner; this interface neither issues a decision nor changes an observation.

# Serialization

Illustrative typed fields are precisely the reference, edition, kind and reported-state fields described in Ownership. Retain explicit Unknown distinct from missing and an owner-reported negative state. This document does not establish a wire format or serialize credentials or actual evidence.

# Testing

Proposed synthetic case `ID140B-8135` — NotRun: Mock P1/P2 both label Same, consolidation outcome NotRun. Prior references remain distinct historical identities. Test uses inert typed descriptors only; no runtime behavior, policy or authority result has been executed.
