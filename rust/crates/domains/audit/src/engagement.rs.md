# engagement.rs

**Contract:** TRUST5-007 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/engagement.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve Book-scoped engagement and findings at current boundary; bind mutation revisions and projected opinions to exact checked finding versions.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

EngagementRevisionConflict has no overwrite.

## Acceptance fixture TRUST5-007-A1

Two changes race from same revision: one accepted, winner’s finding remains.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Review independence at engagement closure

### Ownership

This file owns closure admission for a pinned engagement and reviewer decision.

### Does not own

This file does not own deciding Book grants, financial posting or Security evidence production.

### Invariants

Legacy move accepts listed completed status. Qualified closure binds the exact frozen finding/evidence revision and eligible independent reviewer. A performer cannot satisfy an independent review via another role label; a changed scope or evidence edition requires fresh eligibility and review. Preserve historical completion label without treating it as qualified closure.

### Integration

~~~text
Engagement evidence cut and independent approved review
   ↓
Review independence at engagement closure
   ↓
Assurance publication and oversight
~~~

### Scalability

Close from complete required procedure and reviewer index, not just listed findings.

### Determinism

Freeze engagement, reviewer/performer role identities, edition and reviews; refresh decision authority at closure.

### Resource safety

Use scoped current eligibility and immutable audit history; do not expose inaccessible evidence to a reviewer.

### Errors

ReviewMissing, ReviewerNotIndependent, EvidenceChanged.

### Serialization

Engagement/cut ID, scope edition, review actor and status, original transition result.

### Testing

**Proposed; NotRun.** Performer cannot sign own procedure. Separate eligible reviewer can approve original edition; changing a finding then invalidates that sign-off for the successor.
