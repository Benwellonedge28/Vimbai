<!-- Reading Order; planned design only, no implementation claimed. -->

# Ownership

This file owns stable ordered OCR spans. The pinned owner design declares `src/recognition/ocr/detection/reading_order.rs` at line 873.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 873 of the pinned master; no implementation at this path. Proposed qualified behavior: Choose declared deterministic ordering for blocks and delimiters, keep multiple plausible arrangements separate when ambiguous.

# Integration

~~~text
authorized source, page or recognition evidence
   ↓
Reading Order
   ↓
qualified document, review or downstream consumers
~~~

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

**Proposed; NotRun.** Given: OCR returns fabricated date where two incompatible observations exist. Expected: Retain alternatives and confidence/conflict, no authoritative field until independent validation. Apply the original fixture at this module boundary and retain explicit stage and source evidence.
