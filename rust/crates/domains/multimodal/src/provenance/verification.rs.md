<!-- Domains/Multimodal verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the verification contract for Multimodal `provenance`. The planned target `src/provenance/verification.rs` appears in the pinned master at source line 1561.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. For verification, bind the provenance record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
authorized revision edit or read acceptance
   ↓
Domains/Multimodal verification contract
   ↓
document owner and Accounting draft intake
~~~

# Scalability

No semantic limit is imposed on eligible verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Correct USD150 to USD105; preserve original observation and correction. Approval of the old evidence cannot post the new amount and review creates only a draft candidate. Verify the verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.


## Reconciled original planned verification descriptor (archive semantics retained)

### Ownership

This file owns verify independent source lineage.

### Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

### Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 1561 of the pinned master; no implementation at this path.
Proposed qualified behavior: Confirm scope, type, trusted provenance and full coverage; integrity alone doesn't prove meaning or approved use.

### Integration

```text
authorized source, page or recognition evidence
   ↓
verify independent source lineage
   ↓
qualified document, review or downstream consumers
```

### Scalability

No semantic limit is imposed on eligible source pages, evidence objects or revisions. Use explicit resource budgets and resumable continuations.

### Determinism

Pin stable identity, authority/version and actual temporal basis.

### Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

### Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

### Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

### Testing

Proposed acceptance IDs DOX06, DOX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/provenance/verification.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 1561. No Rust implementation exists at the pinned path.


### File-specific qualification (NotRun)

The planned descriptor compares only independently supplied opaque lineage references, exact source editions and coverage observations. No actual cryptographic verification, grant, disclosure or posting follows. Proposed DOX14 fixture: two identical synthetic restored files have distinct source revision references; the review points to the wrong revision, so retain the historical review and mark the lineage descriptor unresolved without activation.
