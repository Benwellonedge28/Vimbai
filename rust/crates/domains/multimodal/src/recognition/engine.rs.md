# Ownership

This file owns provider-independent recognition facade.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 837; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 837 of the pinned master; no implementation at this path.
Proposed qualified behavior: Use stable input digest, provider/version and supported capabilities; mark unsupported without fabricating dates/amounts.

Reconciliation rule: Document recognition result descriptors preserve competing source observations and unresolved interpretations independently of accepted values.

# Integration

```text
authorized source, page or recognition evidence
   ↓
provider-independent recognition facade
   ↓
qualified document, review or downstream consumers
```

# Scalability

No semantic limit is imposed on eligible source pages, evidence objects or revisions. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

# Testing

Historical case `DOX05` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1402; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional invoice with two incompatible candidate dates; return both source-linked observations and recognition review unresolved.

Proposed acceptance IDs DOX01, DOX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/recognition/engine.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 837. No Rust implementation exists at the pinned path.
