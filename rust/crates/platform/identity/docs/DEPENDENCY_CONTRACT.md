# DEPENDENCY CONTRACT

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md), §§79–80. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Scope approved provider, persistence and clock ports through application composition. Identity emits scoped evidence and does not depend on Domain Identity to resolve KYC or let a provider grant access. Preserve current vimbai_sso boundaries.

## Acceptance and stop condition

Missing authority or unsupported provider cannot establish a session. Inspect exact Cargo/features/build graph; loading the façade initializes no provider.
