# Ownership

This file owns source region mapping.

Exact planned placement: [pinned master](../../../../MULTIMODAL-DESIGN.md) at source line 870; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 870 of the pinned master; no implementation at this path.
Proposed qualified behavior: Preserve original page/coordinate orientation and cropped region digest; confidence may be attached but cannot assert amount/authorization.

Reconciliation rule: Detected text-region metadata keeps original page and area reference distinct from low-confidence amount transcription.

# Integration

```text
authorized source, page or recognition evidence
   ↓
source region mapping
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

Historical case `DOX01` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1398; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional receipt region R1 containing uncertain 12.34; show observed region, candidate text and low-confidence state separately.

Proposed acceptance IDs DOX01, DOX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/recognition/ocr/detection/text_regions.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 870. No Rust implementation exists at the pinned path.
