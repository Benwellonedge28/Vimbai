# Disclose refund evidence selectively

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-048-RETURNS-HANDOFF.md) · [Source trace](../../BATCH-048-SOURCE-TRACE.md).

**Scope and design owners:** [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Book scope, refund record, audience and access revision

**Decision / exact output:** Authorized redacted evidence or refusal

**Qualification and no-effect condition:** Omit provider identifiers and artifacts not permitted for audience

**Legacy compatibility:** Never rewrite original protected record

## Acceptance cases

### B048-statement-disclose-refund-evidence-selectively-01: operation-control

Run exact specified facts. Independently assert the indicated effect or refusal, plus no disallowed owner effects.

### B048-statement-disclose-refund-evidence-selectively-02: original-basis

Change the latest catalogue price, unit mapping or policy version without altering admitted original source evidence. Historical basis stays tied to the source or enters authorized review; no implicit repricing.

### B048-statement-disclose-refund-evidence-selectively-03: capacity-race

Consume the last relevant quantity or money capacity in a competing qualified operation before admission. Stale attempts cannot over-return or over-credit; unchanged historical reads retain their cut.

### B048-statement-disclose-refund-evidence-selectively-04: owner-proof-missing

Preserve numeric totals but remove the decisive qualified source, receipt, inspection, applicable policy or actual report witness. Return explicit uncertainty, refusal or partial status, never invented success.

### B048-statement-disclose-refund-evidence-selectively-05: crash-replay

Interrupt before owner commit and after possible commit but before response in separate runs. Resume original identity; verify exactly one qualified result at most, with unresolved state until readback.

### B048-statement-disclose-refund-evidence-selectively-06: stage-independence

Supply the neighboring stage proof, for example note instead of refund, instead of the required independent witness. Do not promote the target stage or compensate automatically.

### B048-statement-disclose-refund-evidence-selectively-07: scope-and-sign

Substitute equivalent-looking amount or quantity with the wrong role, currency, origin line, account, unit or direction. Distinguish the semantics and refuse unauthorized effects.

### B048-statement-disclose-refund-evidence-selectively-08: frozen-period

Introduce decision or correction after the frozen cut or approval revision changes. Preserve prior view, require separately authorized later fact and never reopen a financial period implicitly.

### B048-statement-disclose-refund-evidence-selectively-09: legacy-and-readback

Exercise the pinned legacy interface against equivalent scoped facts and independently inspect owner data. Preserve compatible fields without converting its status into proof of the proposed profile.
