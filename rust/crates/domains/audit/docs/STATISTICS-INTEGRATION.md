# Statistics integration

**Contract:** TRUST4-AU-07 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4143](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4143). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Submit sealed population and approved method to qualified statistics owner. Retain method edition, uncertainty, result and execution disposition.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

StatisticalMethodUnavailable cannot be replaced with unapproved approximation.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-07-A1)

Qualified exact method unavailable and approximate mode not admitted: no sample result certified.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
