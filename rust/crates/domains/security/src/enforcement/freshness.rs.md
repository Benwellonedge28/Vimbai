# freshness.rs

**Contract:** TRUST5-055 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/enforcement/freshness.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Require current authoritative evidence revisions at protected use and trusted observation time for age-limited facts. Keep cached preflight distinct.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

DecisionFreshnessUnverified causes revalidation before dispatch.

## Acceptance fixture TRUST5-055-A1

Cached positive decision outlives epoch under fresh request; no protected write occurs.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
