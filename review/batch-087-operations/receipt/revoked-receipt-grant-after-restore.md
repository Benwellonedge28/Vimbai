# Revoked receipt grant after restore

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-087-HUSTLE-RELEASE-HANDOFF.md) · [Source trace](../../BATCH-087-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** RestoredReceipt CurrentRole Expiry

**Decision / exact output:** Keep archive protected and deny lookup without private details

**Qualification and no-effect condition:** Possession of archived envelope no current authorization

**Legacy compatibility:** Preserve signed journal staging and Ledger Core boundaries; draft acceptance remains a separate receipt kind.

## Acceptance cases

### B087-receipt-revoked-receipt-grant-after-restore-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B087-receipt-revoked-receipt-grant-after-restore-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B087-receipt-revoked-receipt-grant-after-restore-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B087-receipt-revoked-receipt-grant-after-restore-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B087-receipt-revoked-receipt-grant-after-restore-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B087-receipt-revoked-receipt-grant-after-restore-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B087-receipt-revoked-receipt-grant-after-restore-07: exact-replay

Repeat identical identity and digest; no new effect.

### B087-receipt-revoked-receipt-grant-after-restore-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B087-receipt-revoked-receipt-grant-after-restore-09: interleaving

Race a writer fence, archive cut or capability change; prove exactly one eligible mutation or a stable read.

### B087-receipt-revoked-receipt-grant-after-restore-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B087-receipt-revoked-receipt-grant-after-restore-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B087-receipt-revoked-receipt-grant-after-restore-12: owner-isolation

Assert isolated recovery and rollback cause no outbound dispatch, payments or changes to durable journals.
