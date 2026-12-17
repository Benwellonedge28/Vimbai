# revoked peer.rs

**Contract:** TRUST5-067 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/synchronisation_security/revoked_peer.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Assess peer revocation before new transfers or protected lookup; treat past owner receipts as historic and disclose only under independent current permission.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

PeerRevoked prevents transfer and protected state read.

## Acceptance fixture TRUST5-067-A1

Revoke during qualified session; next message does not advance protected progress.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
