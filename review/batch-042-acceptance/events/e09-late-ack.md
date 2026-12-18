# E09 late ACK

**Proposed synthetic acceptance contract / NotRun.** [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md). [Gate rules](../../BATCH-042-IMPLEMENTATION-GATES.md).

## Given and required test action

A previously authenticated consumer is replaced between delivery and durable ACK

## Required observation

Old generation ACK changes no current checkpoint.

Capture the named owner state or effective admission record independently of the client/transport result. For read-only outcomes, verify no protected write, newly scheduled work, external disclosure or authorization expansion. If owner evidence is unavailable, mark Blocked or NotRun where appropriate, never Pass. Record artifact, source, profile and exact fixture revision.
