# field disclosure.rs

**Contract:** TRUST5-054 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/enforcement/field_disclosure.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Derive allowed resource fields and completeness flags from scoped policy before serialization; never include omitted field names in untrusted diagnostics.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

FieldDisclosureUnqualified withholds required private content.

## Acceptance fixture TRUST5-054-A1

Same object with two scopes yields only individually authorized projections with no leaked counts.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
