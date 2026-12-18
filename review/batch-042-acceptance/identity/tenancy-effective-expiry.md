# tenancy-effective-expiry

**Proposed synthetic acceptance contract / NotRun.** [PLATFORM-IDENTITY-DESIGN.md](../../../rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md) · [TENANCY-DESIGN.md](../../../rust/crates/platform/tenancy/TENANCY-DESIGN.md). [Gate rules](../../BATCH-042-IMPLEMENTATION-GATES.md).

## Given and required test action

Membership applies [10,20), check exact cut 20.

## Required observation

No still-active result at exclusive end or protected effect.

Capture the named owner state or effective admission record independently of the client/transport result. For read-only outcomes, verify no protected write, newly scheduled work, external disclosure or authorization expansion. If owner evidence is unavailable, mark Blocked or NotRun where appropriate, never Pass. Record artifact, source, profile and exact fixture revision.
