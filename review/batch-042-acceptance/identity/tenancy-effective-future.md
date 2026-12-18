# tenancy-effective-future

**Proposed synthetic acceptance contract / NotRun.** [PLATFORM-IDENTITY-DESIGN.md](../../../rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md) · [TENANCY-DESIGN.md](../../../rust/crates/platform/tenancy/TENANCY-DESIGN.md). [Gate rules](../../BATCH-042-IMPLEMENTATION-GATES.md).

## Given and required test action

Membership effective at tick 20; trusted request cut 19 then 20.

## Required observation

19 denies; 20 independently checks current authorization, not retroactive permission.

Capture the named owner state or effective admission record independently of the client/transport result. For read-only outcomes, verify no protected write, newly scheduled work, external disclosure or authorization expansion. If owner evidence is unavailable, mark Blocked or NotRun where appropriate, never Pass. Record artifact, source, profile and exact fixture revision.
