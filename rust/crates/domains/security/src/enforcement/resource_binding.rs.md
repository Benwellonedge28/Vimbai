# resource binding.rs

**Contract:** TRUST5-057 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/enforcement/resource_binding.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Bind requested resource identity and generation plus tenant/Book scope; avoid display-label identity and unauthorized fallback.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ResourceBindingMismatch yields no protected effect or existence signal.

## Acceptance fixture TRUST5-057-A1

Same resource label in two Books; proof from A cannot bind to B.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
