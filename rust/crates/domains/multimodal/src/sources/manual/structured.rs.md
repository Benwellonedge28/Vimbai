# Ownership

This file owns scoped manually typed observations.

Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 593; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 593 of the pinned master; no implementation at this path.
Proposed qualified behavior: Preserve typed user input and locale, distinguish unknown values and never infer validated fields from form completion.

Reconciliation rule: Manual structured candidate corrections preserve original raw quantity/unit observation and explicitly supplied typed replacement independently.

# Integration

```text
authorized source, page or recognition evidence
   ↓
scoped manually typed observations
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

Historical case `DOX13` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1410; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A fictional manually entered record originally quantity '2 bx' is corrected to two boxes; retain old observation and typed proposal with review state.

Proposed acceptance IDs DOX05, DOX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/sources/manual/structured.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 593. No Rust implementation exists at the pinned path.
