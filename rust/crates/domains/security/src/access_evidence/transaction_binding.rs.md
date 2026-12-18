# transaction binding.rs

**Contract:** TRUST5-043 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/transaction_binding.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Bind decision evidence to authority, original operation, Book, canonical amount payload digest and exact generation; preserve owner receipt separately.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

TransactionEvidenceMismatch never confirms effect.

## Acceptance fixture TRUST5-043-A1

Use evidence for changed currency at equal digits; no matching decision.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
