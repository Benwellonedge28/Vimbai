# kyc.rs

**Contract:** TRUST5-036 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/src/kyc.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve original submitted provenance and separate unknown, exact zero, valid precision and malformed values. Admit target precision conversion only through explicit qualified mapping and reviewer evidence.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

KycEvidenceUnqualified cannot satisfy required verification or change regulatory disposition.

## Acceptance fixture TRUST5-036-A1

Test exact zero and malformed income as separate records; neither changes qualification meaning implicitly against compatibility baseline.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
