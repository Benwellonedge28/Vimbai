# Ownership

This file owns currency and amount qualification.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1477; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 1477 of the pinned master; no implementation at this path.
Proposed qualified behavior: Make unit/context explicit; unsupported or ambiguous symbols refuse rather than imply parity or local default.

Reconciliation rule: Currency/unit interpretation review retains original raw candidate separately from a manually proposed typed correction.

# Integration

```text
authorized source, page or recognition evidence
   ↓
currency and amount qualification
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

Historical case `DOX13` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1410; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional document amount 20 with ambiguous currency notation and reviewer proposes USD; preserve raw amount and candidate currency independently of review status.

Proposed acceptance IDs DOX01, DOX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/verification/currency.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 1477. No Rust implementation exists at the pinned path.


---

## Candidate 111: historical subordinate contract, canonical scope

The following prior design is retained as complementary record-only requirements under this same owner-local module. It adds no second module or execution authority; the preceding canonical contract remains authoritative for its own interface and exact owner placement. Any unresolved outcome remains pending; the historical proposed cases remain NotRun. Original alias SHA-256: `e5e312848e9c313c3d531171dc5f62e8fe8f0de39d8a554bd670ba2e7e4506ad`; original archive SHA-256: `21152a39cebf2e74f80ef2a547780bd600584128b0366e84d25baea9df885409`.

<!-- Domains/Multimodal currency contract; planned design only, no implementation claimed. -->

### Ownership

This file owns the currency contract for Multimodal `verification`. The planned target `src/verification/currency.rs` appears in the pinned master at source line 1477.

### Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

### Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For currency, preserve exact serialized type and version with explicit units or time basis. Missing, null, invalid and verified zero must be represented separately.

### Integration

~~~text
versioned media derivative and approved recognition outcome
   ↓
Domains/Multimodal currency contract
   ↓
human correction and structured proposal
~~~

### Scalability

No semantic limit is imposed on eligible currency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** Two observed invoice totals disagree: retain both linked spans, mark unresolved and require review before any accounting handoff. Verify the currency result tracks its own scoped evidence; an unavailable owner result stays unresolved.
