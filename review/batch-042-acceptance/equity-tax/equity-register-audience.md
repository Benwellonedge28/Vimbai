# equity-register-audience

**Proposed synthetic acceptance contract / NotRun.** [EQUITY-DESIGN.md](../../../rust/crates/domains/equity/EQUITY-DESIGN.md) · [TAXATION-DESIGN.md](../../../rust/crates/domains/taxation/TAXATION-DESIGN.md). [Gate rules](../../BATCH-042-IMPLEMENTATION-GATES.md).

## Given and required test action

Valid authenticated user has no register scope, tests request known and unknown synthetic holder IDs.

## Required observation

Both safe public responses disclose no existence or holdings; no mutation either way.

Capture the named owner state or effective admission record independently of the client/transport result. For read-only outcomes, verify no protected write, newly scheduled work, external disclosure or authorization expansion. If owner evidence is unavailable, mark Blocked or NotRun where appropriate, never Pass. Record artifact, source, profile and exact fixture revision.
