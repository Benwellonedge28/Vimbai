> **Do not create this Rust file.** It comes from the earlier identity design. [`verification/verification_result.rs`](../verification_result.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the abstract typed design of `verification_receipt` at `src/verification/evaluation/verification_receipt.rs`, based on `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3896. VerificationReceiptRef associates case revision, owner-attributed outcome label and evidence references with receipt publication status.

# Does not own

The authoritative component retains actual decisions and outcomes. This module has no credentials, identity data, legal decisions, data movement, grants, operational mechanisms, or ability to execute or mutate a record; it does not replace Security, Access Control, Database, Documents, Multimodal or Events.

# Invariants

- A receipt existence is not outcome favorable, publication success or authorization; an earlier case edition cannot qualify later changes.
- Owner-attributed observation and a proposed interface description are separate.
- Type labels do not replace the owning contract or imply implemented behavior.

# Integration

```text
synthetic typed owner-observation references
    ↓
verification_receipt abstract record interface
    ↓
documentary and design-verification consumer
```

The interface exposes descriptive record metadata and explicit observation states only. No effect-producing call is defined.

# Scalability

No semantic limit is imposed on the number of typed `verification_receipt` reference entries. Any actual processing budgets remain with the authoritative owning components; these examples operate on invented descriptors.

# Determinism

For identical opaque reference kinds, editions and reported observations, the result description is identical. Unknown, missing, negative and positive owner observations must remain distinct, and scope differences may not be resolved by display labels.

# Resource safety

Use only synthetic opaque reference labels, with no actual data, credentials, network endpoints, personal attributes or operational state. This design neither performs proof processing nor requests mutation or external communication.

# Errors

Missing scope, absent owner attribution and mismatched editions yield a separate unresolved-description state. An upstream denied or failed outcome remains attributed to that owner; this interface neither issues a decision nor changes an observation.

# Serialization

Illustrative typed fields are precisely the reference, edition, kind and reported-state fields described in Ownership. Retain explicit Unknown distinct from missing and an owner-reported negative state. This document does not establish a wire format or serialize credentials or actual evidence.

# Testing

Proposed synthetic case `ID140B-8258` — NotRun: Mock receipt R1 names C1-v1 Indeterminate; C1-v2 has no result. A display of R1 cannot label C1-v2 verified. Test uses inert typed descriptors only; no runtime behavior, policy or authority result has been executed.
