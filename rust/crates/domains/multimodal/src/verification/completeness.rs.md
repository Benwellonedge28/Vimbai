# Ownership

This file owns page and coverage quality gates.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1474; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 1474 of the pinned master; no implementation at this path.
Proposed qualified behavior: Require terminal manifest, all eligible source digests and expected cardinality. No amount match fills missing page.

Reconciliation rule: Completeness qualification uses original document-page evidence independently of matching visible totals, with missing page references retained.

# Integration

```text
authorized source, page or recognition evidence
   ↓
page and coverage quality gates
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

Historical case `DOX04` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1401; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional upload pages 1 and 3 and absent page 2, yet available total matches a supplied record; mark coverage incomplete and review unresolved.

Proposed acceptance IDs DOX04, DOX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/verification/completeness.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 1474. No Rust implementation exists at the pinned path.


---

## Candidate 111: historical subordinate contract, canonical scope

The following prior design is retained as complementary record-only requirements under this same owner-local module. It adds no second module or execution authority; the preceding canonical contract remains authoritative for its own interface and exact owner placement. Any unresolved outcome remains pending; the historical proposed cases remain NotRun. Original alias SHA-256: `12939ec096cf7a7be9ed333b569a51c1563f542e416ab31b52f03c6111990c09`; original archive SHA-256: `b5fed286620af79ad794e3a54970125e7d75418002c4e08b993a90ca85991f24`.

<!-- Domains/Multimodal completeness contract; planned design only, no implementation claimed. -->

### Ownership

This file owns the completeness contract for Multimodal `verification`. The planned target `src/verification/completeness.rs` appears in the pinned master at source line 1474.

### Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

### Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For completeness, bind the verification record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

### Integration

~~~text
versioned media derivative and approved recognition outcome
   ↓
Domains/Multimodal completeness contract
   ↓
human correction and structured proposal
~~~

### Scalability

No semantic limit is imposed on eligible completeness work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** Two observed invoice totals disagree: retain both linked spans, mark unresolved and require review before any accounting handoff. Verify the completeness result tracks its own scoped evidence; an unavailable owner result stays unresolved.
