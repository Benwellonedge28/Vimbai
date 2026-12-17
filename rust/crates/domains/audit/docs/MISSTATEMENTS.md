# Misstatements

**Contract:** TRUST3-AU-19 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4131](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4131). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Preserve exact observed difference, source and proposed correction, applicable currency and materiality basis, receipt and status. Separate disputed and uncorrected from posted correction.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

CorrectionEvidenceMissing precludes corrected status.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-19-A1)

A journal correction is planned but not posted; detected misstatement remains uncorrected.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
