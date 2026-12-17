# Prevent deposit plus gross bill over-expense

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-053-SUPPLIER-PREPAYMENTS-HANDOFF.md) · [Source trace](../../BATCH-053-SOURCE-TRACE.md).

**Scope and design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [WORKFLOW-DESIGN.md](../../../rust/crates/domains/workflow/WORKFLOW-DESIGN.md)

**Typed input / prestate:** Qualified advance prior recognized separately, later approved vendor bill

**Decision / exact output:** Apply advance with traceable clearing if independently authorized

**Qualification and no-effect condition:** Do not recognize same economic outflow again

**Legacy compatibility:** Prior posted evidence immutable

## Acceptance cases

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-01: operation-control

Apply the exact relevant input and independently inspect the indicated output and forbidden effects.

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-02: wrong-source-role

Substitute equal-looking advance, supplier credit, cash or posting evidence for a different required owner output. Preserve independent facts without changing liability from the substitute.

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-03: competing-capacity

Consume part of the exact source or target concurrently, or advance its expected revision. Refuse stale application and do not overconsume, truncate or double-apply.

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-04: correction-not-transfer

Introduce a linked note revision, provider reversal or proposed application unwind without independent execution proof. Do not invent a reversal, create capacity from invalid source or move funds.

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-05: statement-cut

Move the decisive evidence after the frozen cut or treat it as later recorded with original effective time. Keep prior reproducible and qualify successor only under applicable rules.

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-06: same-number-wrong-scope

Substitute a valid independent record with same amount but wrong Book, supplier role, currency, provider account or document type. Reject unintended equivalence.

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-07: uncertain-original-result

Interrupt before commit and separately after possible commit prior to reply. Resolve exact original identity/digest; uncertain is not absent and must not reissue.

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-08: legacy-profile

Verify pinned creditor/statement shape separately while evaluating this new profile. Legacy tolerance, transport, bank clearing and periodic accrual logic cannot substitute exact proof.

### B053-bridge-prevent-deposit-plus-gross-bill-over-expense-09: negative-effects-and-restore

Re-read qualified historical state in isolated restore and independently inspect stock, journal, provider and notification surfaces where relevant. No duplicate applying, cash posting or fund instruction.
