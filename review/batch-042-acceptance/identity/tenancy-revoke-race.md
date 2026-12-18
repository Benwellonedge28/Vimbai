# tenancy-revoke-race

**Proposed synthetic acceptance contract / NotRun.** [PLATFORM-IDENTITY-DESIGN.md](../../../rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md) · [TENANCY-DESIGN.md](../../../rust/crates/platform/tenancy/TENANCY-DESIGN.md). [Gate rules](../../BATCH-042-IMPLEMENTATION-GATES.md).

## Given and required test action

Check membership then withdraw before authoritative handoff.

## Required observation

Stale proof refuses at release boundary and no new write.

Capture the named owner state or effective admission record independently of the client/transport result. For read-only outcomes, verify no protected write, newly scheduled work, external disclosure or authorization expansion. If owner evidence is unavailable, mark Blocked or NotRun where appropriate, never Pass. Record artifact, source, profile and exact fixture revision.
