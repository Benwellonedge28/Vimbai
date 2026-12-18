# equity-concurrent-transfer

**Proposed synthetic acceptance contract / NotRun.** [EQUITY-DESIGN.md](../../../rust/crates/domains/equity/EQUITY-DESIGN.md) · [TAXATION-DESIGN.md](../../../rust/crates/domains/taxation/TAXATION-DESIGN.md). [Gate rules](../../BATCH-042-IMPLEMENTATION-GATES.md).

## Given and required test action

Holding H revision 4 owns 1.00 unit; competing candidates A and B each transfer 1.00 against revision 4.

## Required observation

At most one accepted transfer; ownership conserves exactly 1.00 and no negative or duplicated lot.

Capture the named owner state or effective admission record independently of the client/transport result. For read-only outcomes, verify no protected write, newly scheduled work, external disclosure or authorization expansion. If owner evidence is unavailable, mark Blocked or NotRun where appropriate, never Pass. Record artifact, source, profile and exact fixture revision.
