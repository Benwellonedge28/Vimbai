# compliance.rs

**Contract:** TRUST5-006 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/compliance.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Retain Book-scoped event/version semantics and attach exact authorized frontier to derived lineage/integrity views.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

AuditFrontierIncomplete prevents complete continuity claim.

## Acceptance fixture TRUST5-006-A1

Missing event cannot be replaced by another Book event or count as verified history.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled implementation contract: Qualify version history read coverage

### Ownership

This file owns scoped version history observations and qualification labels for the existing reader.

### Does not own

This file does not own cryptographic primitives, evidence alteration, external opinions or source-record mutation.

### Invariants

Pinned version_history takes a Book-scoped list bounded to 500 before filtering both resource type and ID and sorting by version; its response lacks a completeness claim. Preserve existing view; a qualified candidate requires a documented scoped cutoff, explicitly verified terminal version, and independent completeness proof, not merely returned rows.

### Integration

~~~text
Audit Book scope, resource type, resource ID and original evidence cut
   ↓
Qualify version history read coverage
   ↓
Authorized audit version history reader
~~~

### Scalability

For qualified scans use scoped cursor and enforce explicit evidence budget; never promote capped legacy view.

### Determinism

Keep resource-type filter and source version ordering scoped; same-resource ID doesn't prove same type.

### Resource safety

Exclude unrelated evidence and return no private contents via diagnostics.

### Errors

IncompleteHistory or ScopeMismatch prevents certification without mutating old records.

### Serialization

Versioned resource type, ID, scope, recorded cutoff, returned versions and optional coverage proof.

### Testing

**Proposed; NotRun.** Original profile case ASX13: equal imported history counts with one unmapped opinion basis do not qualify cutover. Rev176 H: page 501 scoped records and show legacy output alone does not prove complete readback or terminal continuity; a known gap remains incomplete.
