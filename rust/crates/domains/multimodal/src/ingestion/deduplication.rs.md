# Ownership

This file owns source-identity linked logical deduplication.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 653; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 653 of the pinned master; no implementation at this path.
Proposed qualified behavior: Separate content dedupe from business evidence identity; equal totals and supplier name cannot merge bills/captures.

Reconciliation rule: A local duplicate-review observation distinguishes source identity from equal supplier labels or amounts, preserving candidate relationships separately.

# Integration

```text
authorized source, page or recognition evidence
   ↓
source-identity linked logical deduplication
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

Historical case `DOX11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1408; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read two fictional receipt candidates amount 20 and same supplier across source IDs S1/S2; show distinct records and unresolved duplicate claim.

Proposed acceptance IDs DOX02, DOX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/ingestion/deduplication.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 653. No Rust implementation exists at the pinned path.
