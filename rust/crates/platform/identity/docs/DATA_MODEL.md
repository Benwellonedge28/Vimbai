# DATA MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md), §§79–80. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Represent principal, issuer-bound account, credential, factor, challenge, session and evidence separately. Version lifecycle state and bind single-use consumption to its publishing operation. Preserve compatible account/session IDs and keep secrets outside exports.

## Acceptance and stop condition

The same subject label across issuers is not one identity; stale state cannot revive a revoked session. Record owner consumption and publication as independent observations.
