# Continuous audit

**Contract:** TRUST4-AU-03 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4137](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4137). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Evaluate approved versioned rules over contiguous scoped source cut. Advance committed watermark on covered batches only; alerts are observations before review.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

MonitoringCoverageGap freezes coverage boundary.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-03-A1)

Receive batches 19 and 21 without 20: keep watermark 19 and mark incomplete.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
