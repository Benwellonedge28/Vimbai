<!-- Receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns receipt line and total candidate evidence. The pinned owner design declares `src/extraction/documents/receipts.rs` at line 1221.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 1221 of the pinned master; no implementation at this path. Proposed qualified behavior: Separate synthetic amount, observed external tender and reviewed draft, and withhold all posted or paid claims without owner receipts.

# Integration

~~~text
authorized source, page or recognition evidence
   ↓
Receipts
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

**Proposed; NotRun.** Given: Receipt photo captures USD 12.34 with low confidence in decimal separator. Expected: Keep candidate/raw bytes/view provenance. Reviewer correction produces exact 1234 cents draft only, not an expense posted. Apply the original fixture at this module boundary and retain explicit stage and source evidence.
