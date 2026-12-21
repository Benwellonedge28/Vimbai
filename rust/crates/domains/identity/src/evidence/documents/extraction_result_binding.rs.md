# Ownership

This file owns the abstract typed design of `extraction_result_binding` at `src/evidence/documents/extraction_result_binding.rs`, based on `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 572. ExtractionObservationRef records Multimodal-owned opaque extraction evidence edition, document revision and declared output category; unavailable result is Unknown.

# Does not own

The authoritative component retains actual decisions and outcomes. This module has no credentials, identity data, legal decisions, data movement, grants, operational mechanisms, or ability to execute or mutate a record; it does not replace Security, Access Control, Database, Documents, Multimodal or Events.

# Invariants

- Extraction output description is not a document authenticity finding, irrespective of successful extraction status.
- Owner-attributed observation and a proposed interface description are separate.
- Type labels do not replace the owning contract or imply implemented behavior.

# Integration

```text
synthetic typed owner-observation references
    ↓
extraction_result_binding abstract record interface
    ↓
documentary and design-verification consumer
```

The interface exposes descriptive record metadata and explicit observation states only. No effect-producing call is defined.

# Scalability

No semantic limit is imposed on the number of typed `extraction_result_binding` reference entries. Any actual processing budgets remain with the authoritative owning components; these examples operate on invented descriptors.

# Determinism

For identical opaque reference kinds, editions and reported observations, the result description is identical. Unknown, missing, negative and positive owner observations must remain distinct, and scope differences may not be resolved by display labels.

# Resource safety

Use only synthetic opaque reference labels, with no actual data, credentials, network endpoints, personal attributes or operational state. This design neither performs proof processing nor requests mutation or external communication.

# Errors

Missing scope, absent owner attribution and mismatched editions yield a separate unresolved-description state. An upstream denied or failed outcome remains attributed to that owner; this interface neither issues a decision nor changes an observation.

# Serialization

Illustrative typed fields are precisely the reference, edition, kind and reported-state fields described in Ownership. Retain explicit Unknown distinct from missing and an owner-reported negative state. This document does not establish a wire format or serialize credentials or actual evidence.

# Testing

Proposed synthetic case `ID140B-7550` — NotRun: Mock extraction X1 reports Completed for D1-v1; authenticity verdict absent. Report keeps authenticity Unknown. Test uses inert typed descriptors only; no runtime behavior, policy or authority result has been executed.
