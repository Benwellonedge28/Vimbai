# Parent lineage reference

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-093-HUSTLE-OPTIONAL-GROWTH-HANDOFF.md) · [Source trace](../../BATCH-093-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md)

**Typed input / prestate:** SourceRecord ScopedTargetLink ApprovalReceipt

**Decision / exact output:** Record inert provenance association with distinct copying policy

**Qualification and no-effect condition:** No canonical source edit or ownership mutation

**Legacy compatibility:** Preserve document and backup metadata; new archive lineage requires scoped immutable evidence and verified readback.

## Acceptance cases

### B093-archive-parent-lineage-reference-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B093-archive-parent-lineage-reference-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B093-archive-parent-lineage-reference-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B093-archive-parent-lineage-reference-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B093-archive-parent-lineage-reference-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B093-archive-parent-lineage-reference-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B093-archive-parent-lineage-reference-07: exact-replay

Repeat identical identity and digest; no new effect.

### B093-archive-parent-lineage-reference-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B093-archive-parent-lineage-reference-09: interleaving

Race competing profile changes, role revocation or an unresolved pre-cut transaction; prove exactly one eligible mutation or a stable read.

### B093-archive-parent-lineage-reference-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B093-archive-parent-lineage-reference-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B093-archive-parent-lineage-reference-12: owner-isolation

Assert no filings, communications, transfers, financial entries or automatic cross-Book adoption.
