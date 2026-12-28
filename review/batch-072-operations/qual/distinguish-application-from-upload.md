# Distinguish application from upload

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-072-BANK-STATEMENT-IMPORTS-HANDOFF.md) · [Source trace](../../BATCH-072-SOURCE-TRACE.md).

**Scope and design owners:** [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** UploadAck, ManifestReceipt, OwnerResult

**Decision / exact output:** Transferred and admitted states separately labeled

**Qualification and no-effect condition:** Transport success never confirms bank control

**Legacy compatibility:** Keep old upload acknowledgment

## Acceptance cases

### B072-qual-distinguish-application-from-upload-01: control

Run declared fixture and record exact date/currency/sign/amount, row IDs, coverage and independently scoped owner results.

### B072-qual-distinguish-application-from-upload-02: scope

Substitute another Book, native account, provider namespace, date role or currency with similar labels. No foreign match, access or disclosure.

### B072-qual-distinguish-application-from-upload-03: weak-proof

Replace statement bytes, coverage proof, bank observation or posted cashbook with a stub/read status, provider message, balance equality or draft.

### B072-qual-distinguish-application-from-upload-04: boundary

Use missing versus zero, malformed date, wrong sign or one minor-unit difference as applicable; never guess or rebalance.

### B072-qual-distinguish-application-from-upload-05: semantic-replay

Retry same identity/digest then altered digest at same revision; verify original result or explicit conflict, no duplicate row or overwrite.

### B072-qual-distinguish-application-from-upload-06: interleaving

Reorder overlapping artifacts, pending-to-posted successors, changed lines or coverage checkpoints; preserve qualified historical cuts.

### B072-qual-distinguish-application-from-upload-07: interruption

Interrupt before and after possible commit; recover by original scoped operation key, not new import or posting.

### B072-qual-distinguish-application-from-upload-08: legacy

Capture pinned feed dedup and fallback balance or matching behavior separately; do not upgrade it to qualified source proof.

### B072-qual-distinguish-application-from-upload-09: owner-isolation

Verify no inferred category, settlement, journal, income or expense caused by balance agreement or import.
