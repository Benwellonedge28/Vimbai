# context digest.rs

**Contract:** TRUST5-038 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/context_digest.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Canonicalize the approved decision projection under exact codec and domain identifiers with input revision fields preserved; return digest evidence only.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ContextRepresentationUnqualified yields no verifiable record.

## Acceptance fixture TRUST5-038-A1

Same canonical inputs across adapters match; changing allowed policy revision yields different digest.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
