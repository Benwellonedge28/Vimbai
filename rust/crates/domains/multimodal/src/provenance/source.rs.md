# Ownership

This file owns observed issuer and source binding.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1553; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 1553 of the pinned master; no implementation at this path.
Proposed qualified behavior: Separate asserted label and verified provider scope, no granting permission based on document names.

Reconciliation rule: Source provenance distinguishes independent source receipt identities despite identical supplier names and observed amounts.

# Integration

```text
authorized source, page or recognition evidence
   ↓
observed issuer and source binding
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

File-specific proposed acceptance (NotRun): Read two fictional receipt candidates with same labels and values but distinct source IDs S1/S2; keep both provenance links separately.

Proposed acceptance IDs DOX03, DOX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/provenance/source.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 1553. No Rust implementation exists at the pinned path.


---

## Candidate 111: historical subordinate contract, canonical scope

The following prior design is retained as complementary record-only requirements under this same owner-local module. It adds no second module or execution authority; the preceding canonical contract remains authoritative for its own interface and exact owner placement. Any unresolved outcome remains pending; the historical proposed cases remain NotRun. Original alias SHA-256: `e4f9d68870a34de7462f96c96bb0441af02fc762906d5ab7f6f146045134e727`; original archive SHA-256: `212fed6621a119b697c42aa0ef7cc8ae81ad84754ffd44b656f6dce915f24875`.

<!-- Domains/Multimodal source contract; planned design only, no implementation claimed. -->

### Ownership

This file owns the source contract for Multimodal `provenance`. The planned target `src/provenance/source.rs` appears in the pinned master at source line 1553.

### Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

### Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. For source, bind the provenance record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

### Integration

~~~text
authorized revision edit or read acceptance
   ↓
Domains/Multimodal source contract
   ↓
document owner and Accounting draft intake
~~~

### Scalability

No semantic limit is imposed on eligible source work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** Correct USD150 to USD105; preserve original observation and correction. Approval of the old evidence cannot post the new amount and review creates only a draft candidate. Verify the source result tracks its own scoped evidence; an unavailable owner result stays unresolved.
