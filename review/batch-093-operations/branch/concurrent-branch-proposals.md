# Concurrent branch proposals

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-093-HUSTLE-OPTIONAL-GROWTH-HANDOFF.md) · [Source trace](../../BATCH-093-SOURCE-TRACE.md).

**Scope and design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md)

**Typed input / prestate:** Book OriginalProfileRev CompetingPlanIds

**Decision / exact output:** Reserve target profile only after explicit selection and expected revision

**Qualification and no-effect condition:** No last writer wins over approved branch

**Legacy compatibility:** Keep existing tier admission choices unchanged; new profile and entity decision is opt-in.

## Acceptance cases

### B093-branch-concurrent-branch-proposals-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B093-branch-concurrent-branch-proposals-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B093-branch-concurrent-branch-proposals-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B093-branch-concurrent-branch-proposals-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B093-branch-concurrent-branch-proposals-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B093-branch-concurrent-branch-proposals-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B093-branch-concurrent-branch-proposals-07: exact-replay

Repeat identical identity and digest; no new effect.

### B093-branch-concurrent-branch-proposals-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B093-branch-concurrent-branch-proposals-09: interleaving

Race competing profile changes, role revocation or an unresolved pre-cut transaction; prove exactly one eligible mutation or a stable read.

### B093-branch-concurrent-branch-proposals-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B093-branch-concurrent-branch-proposals-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B093-branch-concurrent-branch-proposals-12: owner-isolation

Assert no filings, communications, transfers, financial entries or automatic cross-Book adoption.
