# Ownership

This file owns effective period vs observed date.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1478; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 1478 of the pinned master; no implementation at this path.
Proposed qualified behavior: Record approved date interpretation and timezone/locale, refuse fallback today when OCR dates missing/conflicting.

Reconciliation rule: Date-verification metadata preserves competing observations and declared convention independently of any supplied accepted value.

# Integration

```text
authorized source, page or recognition evidence
   ↓
effective period vs observed date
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

File-specific proposed acceptance (NotRun): Read fictional source 01/02 with two incompatible interpreted dates; expose alternatives and no verified date until a supplied decision resolves them.

Proposed acceptance IDs DOX05, DOX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/verification/dates.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 1478. No Rust implementation exists at the pinned path.


## Canonical placement reconciliation (NotRun)

The original misplaced dates contract maps uniquely to this existing verification target in the pinned master at line 1478. Preserve the original effective-period versus observed-date rule and its explicit alternatives; the supplementary archive scope and case below do not create a second module, independently approved interpretation or authority.

Reconciliation rule: An observed date text and accepted date candidate each carry a distinct typed state and convention edition. Missing, explicit null, invalid and supported/verified observation states remain separately representable and cannot collapse to a default current date.

File-specific proposed acceptance (NotRun): Use fabricated document date label 02/03 with two incompatible convention editions and a third null observation; preserve both candidate dates and null separately, leaving accepted-date status unresolved. Original [M03](../../MULTIMODAL-ACCEPTANCE-173.md#m03) remains NotRun.

### Ownership

This file owns the dates contract for Multimodal `verification`. The planned target `src/verification/dates.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1478.

### Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

### Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For dates, preserve exact serialized type and version with explicit units or time basis. Missing, null, invalid and verified zero must be represented separately.

### Integration

```text
versioned media derivative and approved recognition outcome
   ↓
dates
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible dates work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [M03](../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
