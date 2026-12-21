# Ownership

This file owns source modality and scoped identity.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 540; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 540 of the pinned master; no implementation at this path.
Proposed qualified behavior: Record capture device/provider alias, stream identity and evidence capabilities without exposing secret or claimed grant.

Reconciliation rule: A capture source descriptor retains exact original capture identity and supplied receipt reference across repeated historical observations.

# Integration

```text
authorized source, page or recognition evidence
   ↓
source modality and scoped identity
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

Historical case `DOX02` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1399; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read two identical supplied observations referencing C1/R1; display one original source record identity, never manufacture C2.

Proposed acceptance IDs DOX02, DOX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/sources/descriptor.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 540. No Rust implementation exists at the pinned path.
