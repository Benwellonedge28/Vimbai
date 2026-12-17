# Separate initial provider fee from later dispute fee

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-055-POST-SETTLEMENT-DISPUTES-HANDOFF.md) · [Source trace](../../BATCH-055-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** Acquiring0.50 and dispute fee1 with different evidence

**Decision / exact output:** Two categorized provider charge observations

**Qualification and no-effect condition:** No combining amounts merely because provider matches

**Legacy compatibility:** Keep independent fee sources

## Acceptance cases

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-01: operation-control

Run exact control and independently prove outcome plus absence of forbidden effects.

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-02: notice-versus-actual

Substitute provider notice, final disposition, expected debit, actual bank observation or journal status for the decisive proof. Do not promote missing owner stages.

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-03: principal-and-fee

Omit explicit fee evidence or exceed original qualified principal capacity while keeping same debit total. Retain unresolved residual or refusal; no clipping or guessed fee.

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-04: later-cut-and-recovery

Introduce later debit, cancellation or qualified actual recovery. Keep original frozen and do not infer fee recovery, reversal or prior-period change.

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-05: duplicate-or-conflicting-revision

Replay same digest and separately supply changed revision bytes or different same-amount fact. No duplicate case allocation or overwrite.

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-06: scope-and-sign

Use wrong tenant, Book, provider, merchant, polarity or currency while preserving apparent amount. No unqualified match or fallback.

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-07: interrupted-owner

Interrupt before commitment and after possible commitment but before reply. Resolve same exact semantic identity; unknown does not permit a fresh ID.

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-08: partial-versus-netted

Where relevant replace direct debit by partial evidence or netted provider batch. Require scoped components; do not fabricate extra cash flow.

### B055-bridge-separate-initial-provider-fee-from-later-dispute-fee-09: legacy-and-negative-effects

Preserve pinned observable behavior and independently assert no automatic contest, refund, outreach, AR effect, posting or inventory return.
