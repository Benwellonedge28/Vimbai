# ar-residue

**Proposed synthetic acceptance contract / NotRun.** [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md) · [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). [Gate rules](../../BATCH-042-IMPLEMENTATION-GATES.md).

## Given and required test action

Remittance USD 10, valid allocations USD 7 to A and USD 2 to B, with both scoped revisions current.

## Required observation

Apply USD 9 using permitted authority and retain USD 1 unapplied; no invented third allocation or posting inference.

Capture the named owner state or effective admission record independently of the client/transport result. For read-only outcomes, verify no protected write, newly scheduled work, external disclosure or authorization expansion. If owner evidence is unavailable, mark Blocked or NotRun where appropriate, never Pass. Record artifact, source, profile and exact fixture revision.
