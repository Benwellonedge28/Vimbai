> **Do not create this Rust file.** It comes from the earlier identity design. [`assurance/lifecycle/validity.rs`](../../assurance/lifecycle/validity.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the abstract typed design of `expiry` at `src/verification/lifecycle/expiry.rs`, based on `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3913. VerificationExpiryObservation binds case revision and reported expiry state; evidence history is not deleted by expiry descriptions.

# Does not own

The authoritative component retains actual decisions and outcomes. This module has no credentials, identity data, legal decisions, data movement, grants, operational mechanisms, or ability to execute or mutate a record; it does not replace Security, Access Control, Database, Documents, Multimodal or Events.

# Invariants

- Expired current assessment does not erase prior reported outcome or grant current authorization.
- Owner-attributed observation and a proposed interface description are separate.
- Type labels do not replace the owning contract or imply implemented behavior.

# Integration

```text
synthetic typed owner-observation references
    ↓
expiry abstract record interface
    ↓
documentary and design-verification consumer
```

The interface exposes descriptive record metadata and explicit observation states only. No effect-producing call is defined.

# Scalability

No semantic limit is imposed on the number of typed `expiry` reference entries. Any actual processing budgets remain with the authoritative owning components; these examples operate on invented descriptors.

# Determinism

For identical opaque reference kinds, editions and reported observations, the result description is identical. Unknown, missing, negative and positive owner observations must remain distinct, and scope differences may not be resolved by display labels.

# Resource safety

Use only synthetic opaque reference labels, with no actual data, credentials, network endpoints, personal attributes or operational state. This design neither performs proof processing nor requests mutation or external communication.

# Errors

Missing scope, absent owner attribution and mismatched editions yield a separate unresolved-description state. An upstream denied or failed outcome remains attributed to that owner; this interface neither issues a decision nor changes an observation.

# Serialization

Illustrative typed fields are precisely the reference, edition, kind and reported-state fields described in Ownership. Retain explicit Unknown distinct from missing and an owner-reported negative state. This document does not establish a wire format or serialize credentials or actual evidence.

# Testing

Proposed synthetic case `ID140B-8262` — NotRun: Mock C1-v1 historical Verified and C1-v2 owner-reported Expired both remain separately attributed. Test uses inert typed descriptors only; no runtime behavior, policy or authority result has been executed.
