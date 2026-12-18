# ACCESS CONTROL INTEGRATION

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md), §§79–80. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Identity’s compatibility role claims are not current grants. Scope principal evidence, RBAC and ABAC evaluation, Tenancy membership and Security conditions separately; the resource owner holds the effect gate.

## Acceptance and stop condition

A formerly valid role cannot act after revocation. Independently inspect the current scope and absence of writes after a stale or foreign claim.
