# Report scoped net bank figures

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-055-POST-SETTLEMENT-DISPUTES-HANDOFF.md) · [Source trace](../../BATCH-055-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md)

**Typed input / prestate:** Covered +11.50, later -5, optional qualifying +4

**Decision / exact output:** Aggregate USD6.50 or USD10.50 when applicable

**Qualification and no-effect condition:** Exact scope/coverage; not net sales

**Legacy compatibility:** Expose raw signed movements

## Acceptance cases

### B055-liab-report-scoped-net-bank-figures-01: operation-control

Run exact control and independently prove outcome plus absence of forbidden effects.

### B055-liab-report-scoped-net-bank-figures-02: notice-versus-actual

Substitute provider notice, final disposition, expected debit, actual bank observation or journal status for the decisive proof. Do not promote missing owner stages.

### B055-liab-report-scoped-net-bank-figures-03: principal-and-fee

Omit explicit fee evidence or exceed original qualified principal capacity while keeping same debit total. Retain unresolved residual or refusal; no clipping or guessed fee.

### B055-liab-report-scoped-net-bank-figures-04: later-cut-and-recovery

Introduce later debit, cancellation or qualified actual recovery. Keep original frozen and do not infer fee recovery, reversal or prior-period change.

### B055-liab-report-scoped-net-bank-figures-05: duplicate-or-conflicting-revision

Replay same digest and separately supply changed revision bytes or different same-amount fact. No duplicate case allocation or overwrite.

### B055-liab-report-scoped-net-bank-figures-06: scope-and-sign

Use wrong tenant, Book, provider, merchant, polarity or currency while preserving apparent amount. No unqualified match or fallback.

### B055-liab-report-scoped-net-bank-figures-07: interrupted-owner

Interrupt before commitment and after possible commitment but before reply. Resolve same exact semantic identity; unknown does not permit a fresh ID.

### B055-liab-report-scoped-net-bank-figures-08: partial-versus-netted

Where relevant replace direct debit by partial evidence or netted provider batch. Require scoped components; do not fabricate extra cash flow.

### B055-liab-report-scoped-net-bank-figures-09: legacy-and-negative-effects

Preserve pinned observable behavior and independently assert no automatic contest, refund, outreach, AR effect, posting or inventory return.
