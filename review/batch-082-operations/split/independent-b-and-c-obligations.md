# Independent B and C obligations

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-082-HOUSEHOLD-SHARED-COSTS-HANDOFF.md) · [Source trace](../../BATCH-082-SOURCE-TRACE.md).

**Scope and design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [CALCULATIONS-DESIGN.md](../../../rust/crates/calculations/CALCULATIONS-DESIGN.md)

**Typed input / prestate:** ApprovedSplit A B C Share30

**Decision / exact output:** Create B→A30 and C→A30 with unique IDs

**Qualification and no-effect condition:** Do not pool or conflate counterparty identities

**Legacy compatibility:** Preserve universal Book authority and scope. Do not route household merchant costs as savings contributions.

## Acceptance cases

### B082-split-independent-b-and-c-obligations-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B082-split-independent-b-and-c-obligations-02: scope

Change the Book, member, obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B082-split-independent-b-and-c-obligations-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B082-split-independent-b-and-c-obligations-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B082-split-independent-b-and-c-obligations-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B082-split-independent-b-and-c-obligations-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B082-split-independent-b-and-c-obligations-07: exact-replay

Repeat identical identity and digest; no new effect.

### B082-split-independent-b-and-c-obligations-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B082-split-independent-b-and-c-obligations-09: interleaving

Race a consent revision, membership change or competing application; prove exactly one eligible mutation or a stable read.

### B082-split-independent-b-and-c-obligations-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B082-split-independent-b-and-c-obligations-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B082-split-independent-b-and-c-obligations-12: owner-isolation

Assert no outbound transfer, general-ledger effect, or change to either Household or personal cash.
