# Ownership

This file owns observed and knowledge time trace.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1559; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 1559 of the pinned master; no implementation at this path.
Proposed qualified behavior: Persist valid time, capture and reviewer/ingest cut separately, no invention of missing timestamp.

Reconciliation rule: Temporal provenance records source observation timestamps separately from competing extracted date candidates.

# Integration

```text
authorized source, page or recognition evidence
   ↓
observed and knowledge time trace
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

File-specific proposed acceptance (NotRun): Read fictional scan captured T1 and observed two incompatible candidate invoice dates; retain capture timestamp and both unresolved candidate dates.

Proposed acceptance IDs DOX05, DOX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/provenance/timestamps.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 1559. No Rust implementation exists at the pinned path.


---

## Candidate 111: historical subordinate contract, canonical scope

The following prior design is retained as complementary record-only requirements under this same owner-local module. It adds no second module or execution authority; the preceding canonical contract remains authoritative for its own interface and exact owner placement. Any unresolved outcome remains pending; the historical proposed cases remain NotRun. Original alias SHA-256: `1af0368a2995e11ef2cb2faf6b056bb2efc007045034d625d95e49dc5cc55c98`; original archive SHA-256: `0e5650899647fadd2e468b6908aad5b20dc0074ee517375effba1b571a5690da`.

<!-- Domains/Multimodal timestamps contract; planned design only, no implementation claimed. -->

### Ownership

This file owns the timestamps contract for Multimodal `provenance`. The planned target `src/provenance/timestamps.rs` appears in the pinned master at source line 1559.

### Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

### Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. For timestamps, preserve exact serialized type and version with explicit units or time basis. Missing, null, invalid and verified zero must be represented separately.

### Integration

~~~text
authorized revision edit or read acceptance
   ↓
Domains/Multimodal timestamps contract
   ↓
document owner and Accounting draft intake
~~~

### Scalability

No semantic limit is imposed on eligible timestamps work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** Correct USD150 to USD105; preserve original observation and correction. Approval of the old evidence cannot post the new amount and review creates only a draft candidate. Verify the timestamps result tracks its own scoped evidence; an unavailable owner result stays unresolved.
