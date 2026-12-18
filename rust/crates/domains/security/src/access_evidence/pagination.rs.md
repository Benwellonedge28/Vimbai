# pagination.rs

**Contract:** TRUST5-039 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/pagination.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Bind page continuation to scope, approved field projection, authority generation and stable sort; check permission before count or returning rows.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

EvidenceCursorMismatch discloses no private pagination details.

## Acceptance fixture TRUST5-039-A1

Two items tie on sort key and both are returned once in valid scope; other Book receives no rows.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
