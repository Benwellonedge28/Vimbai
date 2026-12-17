# Prevent bank and provider duplicate recognition

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-055-POST-SETTLEMENT-DISPUTES-HANDOFF.md) · [Source trace](../../BATCH-055-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [TAXATION-DESIGN.md](../../../rust/crates/domains/taxation/TAXATION-DESIGN.md)

**Typed input / prestate:** Same qualified debit mapped across feeds and journal candidate

**Decision / exact output:** One scoped recognition source at most

**Qualification and no-effect condition:** Provider evidence and bank witness are not two cash events

**Legacy compatibility:** Keep both links

## Acceptance cases

### B055-close-prevent-bank-and-provider-duplicate-recognition-01: operation-control

Run exact control and independently prove outcome plus absence of forbidden effects.

### B055-close-prevent-bank-and-provider-duplicate-recognition-02: notice-versus-actual

Substitute provider notice, final disposition, expected debit, actual bank observation or journal status for the decisive proof. Do not promote missing owner stages.

### B055-close-prevent-bank-and-provider-duplicate-recognition-03: principal-and-fee

Omit explicit fee evidence or exceed original qualified principal capacity while keeping same debit total. Retain unresolved residual or refusal; no clipping or guessed fee.

### B055-close-prevent-bank-and-provider-duplicate-recognition-04: later-cut-and-recovery

Introduce later debit, cancellation or qualified actual recovery. Keep original frozen and do not infer fee recovery, reversal or prior-period change.

### B055-close-prevent-bank-and-provider-duplicate-recognition-05: duplicate-or-conflicting-revision

Replay same digest and separately supply changed revision bytes or different same-amount fact. No duplicate case allocation or overwrite.

### B055-close-prevent-bank-and-provider-duplicate-recognition-06: scope-and-sign

Use wrong tenant, Book, provider, merchant, polarity or currency while preserving apparent amount. No unqualified match or fallback.

### B055-close-prevent-bank-and-provider-duplicate-recognition-07: interrupted-owner

Interrupt before commitment and after possible commitment but before reply. Resolve same exact semantic identity; unknown does not permit a fresh ID.

### B055-close-prevent-bank-and-provider-duplicate-recognition-08: partial-versus-netted

Where relevant replace direct debit by partial evidence or netted provider batch. Require scoped components; do not fabricate extra cash flow.

### B055-close-prevent-bank-and-provider-duplicate-recognition-09: legacy-and-negative-effects

Preserve pinned observable behavior and independently assert no automatic contest, refund, outreach, AR effect, posting or inventory return.
