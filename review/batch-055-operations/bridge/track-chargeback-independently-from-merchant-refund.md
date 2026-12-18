# Track chargeback independently from merchant refund

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-055-POST-SETTLEMENT-DISPUTES-HANDOFF.md) · [Source trace](../../BATCH-055-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** Provider debit5 plus unqualified duplicate customer refund request

**Decision / exact output:** Distinct fact and request; no provider operation

**Qualification and no-effect condition:** Compare lineage before either qualified accounting action

**Legacy compatibility:** Keep old refund seam scoped

## Acceptance cases

### B055-bridge-track-chargeback-independently-from-merchant-refund-01: operation-control

Run exact control and independently prove outcome plus absence of forbidden effects.

### B055-bridge-track-chargeback-independently-from-merchant-refund-02: notice-versus-actual

Substitute provider notice, final disposition, expected debit, actual bank observation or journal status for the decisive proof. Do not promote missing owner stages.

### B055-bridge-track-chargeback-independently-from-merchant-refund-03: principal-and-fee

Omit explicit fee evidence or exceed original qualified principal capacity while keeping same debit total. Retain unresolved residual or refusal; no clipping or guessed fee.

### B055-bridge-track-chargeback-independently-from-merchant-refund-04: later-cut-and-recovery

Introduce later debit, cancellation or qualified actual recovery. Keep original frozen and do not infer fee recovery, reversal or prior-period change.

### B055-bridge-track-chargeback-independently-from-merchant-refund-05: duplicate-or-conflicting-revision

Replay same digest and separately supply changed revision bytes or different same-amount fact. No duplicate case allocation or overwrite.

### B055-bridge-track-chargeback-independently-from-merchant-refund-06: scope-and-sign

Use wrong tenant, Book, provider, merchant, polarity or currency while preserving apparent amount. No unqualified match or fallback.

### B055-bridge-track-chargeback-independently-from-merchant-refund-07: interrupted-owner

Interrupt before commitment and after possible commitment but before reply. Resolve same exact semantic identity; unknown does not permit a fresh ID.

### B055-bridge-track-chargeback-independently-from-merchant-refund-08: partial-versus-netted

Where relevant replace direct debit by partial evidence or netted provider batch. Require scoped components; do not fabricate extra cash flow.

### B055-bridge-track-chargeback-independently-from-merchant-refund-09: legacy-and-negative-effects

Preserve pinned observable behavior and independently assert no automatic contest, refund, outreach, AR effect, posting or inventory return.
