# INVARIANTS

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md), §§79–80. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

A completed proof may create scoped authentication evidence, not resource access. A continuation waiting for MFA is not a session. Expired, foreign or reused proof must fail before protected effects.

## Acceptance and stop condition

Before an uncertain attempt can repeat, resolve its original operation. Retain synthetic evidence of no duplicate consume and no protected write under stale policy.
