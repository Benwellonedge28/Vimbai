# TENANCY INTEGRATION

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md), §§79–80. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Use trusted ingress and verified Tenancy membership. Provider alias, email domain and claimed organisation do not establish membership. Keep IdP configuration and session bindings distinct per organisation.

## Acceptance and stop condition

An identical alias across organisations does not imply identity or guest access. Removing membership blocks protected effects without deleting identity or defaulting to another tenant.
