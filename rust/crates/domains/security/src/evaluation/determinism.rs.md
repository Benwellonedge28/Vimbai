# determinism.rs

**Contract:** TRUST5-059 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/evaluation/determinism.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Base repeatable evaluation on frozen policy, evidence, trusted time input and explicit evaluation budgets. Avoid relying on unstable input iteration order.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

DeterministicInputUnavailable prevents reproducibility claim.

## Acceptance fixture TRUST5-059-A1

Permute semantically unordered input evidence; canonical outcome and admissible reason order match.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
