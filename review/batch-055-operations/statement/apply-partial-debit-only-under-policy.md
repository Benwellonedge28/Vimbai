# Apply partial debit only under policy

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-055-POST-SETTLEMENT-DISPUTES-HANDOFF.md) · [Source trace](../../BATCH-055-SOURCE-TRACE.md).

**Scope and design owners:** [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [INTEGRATIONS-DESIGN.md](../../../rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Expected5, verified independent debit3

**Decision / exact output:** Remaining2 only after approved partial application

**Qualification and no-effect condition:** Strict profile holds exact mismatch

**Legacy compatibility:** Original expected5 preserved

## Acceptance cases

### B055-statement-apply-partial-debit-only-under-policy-01: operation-control

Run exact control and independently prove outcome plus absence of forbidden effects.

### B055-statement-apply-partial-debit-only-under-policy-02: notice-versus-actual

Substitute provider notice, final disposition, expected debit, actual bank observation or journal status for the decisive proof. Do not promote missing owner stages.

### B055-statement-apply-partial-debit-only-under-policy-03: principal-and-fee

Omit explicit fee evidence or exceed original qualified principal capacity while keeping same debit total. Retain unresolved residual or refusal; no clipping or guessed fee.

### B055-statement-apply-partial-debit-only-under-policy-04: later-cut-and-recovery

Introduce later debit, cancellation or qualified actual recovery. Keep original frozen and do not infer fee recovery, reversal or prior-period change.

### B055-statement-apply-partial-debit-only-under-policy-05: duplicate-or-conflicting-revision

Replay same digest and separately supply changed revision bytes or different same-amount fact. No duplicate case allocation or overwrite.

### B055-statement-apply-partial-debit-only-under-policy-06: scope-and-sign

Use wrong tenant, Book, provider, merchant, polarity or currency while preserving apparent amount. No unqualified match or fallback.

### B055-statement-apply-partial-debit-only-under-policy-07: interrupted-owner

Interrupt before commitment and after possible commitment but before reply. Resolve same exact semantic identity; unknown does not permit a fresh ID.

### B055-statement-apply-partial-debit-only-under-policy-08: partial-versus-netted

Where relevant replace direct debit by partial evidence or netted provider batch. Require scoped components; do not fabricate extra cash flow.

### B055-statement-apply-partial-debit-only-under-policy-09: legacy-and-negative-effects

Preserve pinned observable behavior and independently assert no automatic contest, refund, outreach, AR effect, posting or inventory return.
