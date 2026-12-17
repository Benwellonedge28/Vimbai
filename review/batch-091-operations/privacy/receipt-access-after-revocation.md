# Receipt access after revocation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-091-HUSTLE-MIXED-EXPENSE-HANDOFF.md) · [Source trace](../../BATCH-091-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** CurrentGrant OldCaptureOwner ArchivedRef

**Decision / exact output:** Gate current authorized read; keep financial history immutable

**Qualification and no-effect condition:** Do not expose old attachment ID on deny

**Legacy compatibility:** Keep document and Book context authorities separate. Selection and access do not automatically authorize private originals.

## Acceptance cases

### B091-privacy-receipt-access-after-revocation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B091-privacy-receipt-access-after-revocation-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B091-privacy-receipt-access-after-revocation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B091-privacy-receipt-access-after-revocation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B091-privacy-receipt-access-after-revocation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B091-privacy-receipt-access-after-revocation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B091-privacy-receipt-access-after-revocation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B091-privacy-receipt-access-after-revocation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B091-privacy-receipt-access-after-revocation-09: interleaving

Race competing payer matches, cash recognition or period fencing; prove exactly one eligible mutation or a stable read.

### B091-privacy-receipt-access-after-revocation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B091-privacy-receipt-access-after-revocation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B091-privacy-receipt-access-after-revocation-12: owner-isolation

Assert no external transfer or automatic cross-Book write; only qualified journal commands affect Book balances.
