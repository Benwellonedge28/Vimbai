# Guard Book switching

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-048-RETURNS-HANDOFF.md) · [Source trace](../../BATCH-048-SOURCE-TRACE.md).

**Scope and design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** R1 draft scoped B1, active UI B2

**Decision / exact output:** Neither draft contents nor hints disclosed under B2

**Qualification and no-effect condition:** Require exact current scope before read and write

**Legacy compatibility:** Book navigation itself unchanged

## Acceptance cases

### B048-client-guard-book-switching-01: operation-control

Run exact specified facts. Independently assert the indicated effect or refusal, plus no disallowed owner effects.

### B048-client-guard-book-switching-02: original-basis

Change the latest catalogue price, unit mapping or policy version without altering admitted original source evidence. Historical basis stays tied to the source or enters authorized review; no implicit repricing.

### B048-client-guard-book-switching-03: capacity-race

Consume the last relevant quantity or money capacity in a competing qualified operation before admission. Stale attempts cannot over-return or over-credit; unchanged historical reads retain their cut.

### B048-client-guard-book-switching-04: owner-proof-missing

Preserve numeric totals but remove the decisive qualified source, receipt, inspection, applicable policy or actual report witness. Return explicit uncertainty, refusal or partial status, never invented success.

### B048-client-guard-book-switching-05: crash-replay

Interrupt before owner commit and after possible commit but before response in separate runs. Resume original identity; verify exactly one qualified result at most, with unresolved state until readback.

### B048-client-guard-book-switching-06: stage-independence

Supply the neighboring stage proof, for example note instead of refund, instead of the required independent witness. Do not promote the target stage or compensate automatically.

### B048-client-guard-book-switching-07: scope-and-sign

Substitute equivalent-looking amount or quantity with the wrong role, currency, origin line, account, unit or direction. Distinguish the semantics and refuse unauthorized effects.

### B048-client-guard-book-switching-08: frozen-period

Introduce decision or correction after the frozen cut or approval revision changes. Preserve prior view, require separately authorized later fact and never reopen a financial period implicitly.

### B048-client-guard-book-switching-09: legacy-and-readback

Exercise the pinned legacy interface against equivalent scoped facts and independently inspect owner data. Preserve compatible fields without converting its status into proof of the proposed profile.
