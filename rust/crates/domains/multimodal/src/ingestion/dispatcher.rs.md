# Ownership

This file owns scope-bound ingestion routing.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 650 for `rust/crates/domains/multimodal/src/ingestion/dispatcher.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 650 of the pinned master; no implementation at this path.
Proposed qualified behavior: Select eligible provider and budget by purpose, input media and local/network policy; routing response isn't durable storage receipt.

Reconciliation rule: Ingestion dispatch report links original intake reference and opaque declared work class; dispatch label is not an independent persisted intake receipt.

# Integration

```text
authorized source, page or recognition evidence
   ↓
scope-bound ingestion routing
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

File-specific proposed acceptance (NotRun): An inert dispatch descriptor is marked assigned but receipt reference missing. Keep document intake unconfirmed; no provider contact or transfer.

Case trace: [PROFILE-ACCEPTANCE.md](../../../../platform/books/PROFILE-ACCEPTANCE.md) / DOX02.

Proposed acceptance IDs DOX02, DOX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/ingestion/dispatcher.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 650. No Rust implementation exists at the pinned path.
