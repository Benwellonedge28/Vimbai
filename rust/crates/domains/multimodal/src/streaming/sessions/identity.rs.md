# Ownership

This file owns scoped stream and document IDs.

Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 688; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 688 of the pinned master; no implementation at this path.
Proposed qualified behavior: Session and manifest digests are bound to scope, device generation and purpose; no cross-Book token replay.

Reconciliation rule: A local capture session identity remains separate from its durable object/receipt references and repeated observed responses preserve the original session.

# Integration

```text
authorized source, page or recognition evidence
   ↓
scoped stream and document IDs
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

Historical case `DOX02` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1399; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read hypothetical capture session S1 with repeated identical receipt R1; preserve S1/R1 without counting a second session.

Proposed acceptance IDs DOX02, DOX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/streaming/sessions/identity.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 688. No Rust implementation exists at the pinned path.
