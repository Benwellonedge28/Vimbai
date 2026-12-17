# tenancy-reconnect-revoked

**Proposed synthetic acceptance contract / NotRun.** [PLATFORM-IDENTITY-DESIGN.md](../../../rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md) · [TENANCY-DESIGN.md](../../../rust/crates/platform/tenancy/TENANCY-DESIGN.md). [Gate rules](../../BATCH-042-IMPLEMENTATION-GATES.md).

## Given and required test action

Offline provisional pending record then reconnect to authoritative revoked membership.

## Required observation

No apply or retirement from transport ACK; preserve required history.

Capture the named owner state or effective admission record independently of the client/transport result. For read-only outcomes, verify no protected write, newly scheduled work, external disclosure or authorization expansion. If owner evidence is unavailable, mark Blocked or NotRun where appropriate, never Pass. Record artifact, source, profile and exact fixture revision.
