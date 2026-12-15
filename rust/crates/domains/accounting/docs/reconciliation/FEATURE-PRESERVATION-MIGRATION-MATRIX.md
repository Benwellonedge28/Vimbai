# Feature preservation and migration gate

Baseline 2d52888d0b9532e0b9586e251aad44dc9bfca575. Derived from preliminary source register, not full implementation inspection. All 44 source files retained until migration evidence passes.

| Existing file | Required preservation/correction | Acceptance | Status |
|---|---|---|---|
| ledger_book.rs | Inspect actual writes and kernel contracts; retain legacy verification via authoritative ledger migration, not a second ledger. | Legacy and exact entries verify; only committed entries contribute. | Open — full body and callers unverified |
| bookkeeping.rs | Resolve accounts by policy; preserve vouchers and working papers; correct capital treatment with explicit migration. | Unknown category fails explicitly; capital movements remain included. | Open — full body and callers unverified |
| subsidiary_journals.rs | Use semantic mappings; review tax recognition against applicable policy; preserve atomic document/posting linkage. | Custom chart works; collected agency tax not revenue; retry produces one posting. | Open — full body and callers unverified |
| depreciation.rs | Preserve reuse; verify calculation authority upstream; accept versioned charge evidence. | Repeated charge cannot post twice. | Open — full body and callers unverified |
| accruals.rs | Reuse allocation capability where available; retain recognition timing and reversals. | Parts conserve total; reversal linked to original. | Open — full body and callers unverified |
| revenue_recognition.rs | Require supported allocation policy and conserved total; retain historical results with versioned correction. | Mixed prices reject or resolve explicitly; allocation sums exactly. | Open — full body and callers unverified |
| facts.rs | Keep legacy adapter; introduce extensible fact schema and treatment resolution. | Unknown consumer with registered fact succeeds; unsupported fact fails explicitly. | Open — full body and callers unverified |
| chart.rs | Keep templates as data; allow new templates without engine edits. | Custom template seeds idempotently. | Open — full body and callers unverified |
| payroll.rs | Consume payroll facts and policy mappings; preserve deduction breakdown. | Posting reconciles to run; no rate recomputation. | Open — full body and callers unverified |
| company_accounting.rs | Verify ownership and tax contracts; retain accounting equity treatment; use authoritative rates and precision. | Different authorized rates work; no duplicate shareholder record. | Open — full body and callers unverified |
| departments.rs | Consume costing and workforce facts; no invented inputs; preserve accounting allocation result. | Actual headcount weights and inclusion rules respected. | Open — full body and callers unverified |
| standards.rs | Verify common/regulatory catalogue authority; unknown evidence indeterminate; preserve versioned history. | Missing evidence never passes; old assessment reproducible. | Open — full body and callers unverified |
| ifrs_reports.rs | Extensible statement semantics and provenance; reporting owns rendering. | New statement definition works; unsupported evidence flagged. | Open — full body and callers unverified |
| periods.rs | Use common calendar and authoritative posting guard; support arbitrary configured periods. | Statements available without closing; protected period rejects posting. | Open — full body and callers unverified |
| year_end_close.rs | Preserve optional close policy; verify snapshot and ledger idempotency; no close prerequisite for reporting. | Repeat close has one effect; reports work before close. | Open — full body and callers unverified |
| exchange.rs | Use semantic account roles; preserve realized/unrealized distinction. | Renamed account retains correct treatment. | Open — full body and callers unverified |
| fx_revaluation.rs | Reuse shared FX capability; verify rate provenance and policy timing. | Missing rate fails; exact difference reproducible. | Open — full body and callers unverified |
| fx_settlement.rs | Retain common reuse; explicit typed side and legacy compatibility. | Unknown side rejected in new contract; payable and receivable reconcile. | Open — full body and callers unverified |
| aged_payables.rs | Preserve as-of settlement, credits and unreadable dates; consume authoritative payable facts. | Explicit settlement and residual reconcile to ledger. | Open — full body and callers unverified |
| aged_receivables.rs | Preserve due-date ageing, credits and receipt matching; consume receivable facts. | Partial receipt and overpayment remain visible. | Open — full body and callers unverified |
| ageing.rs | Replace fixed bands with versioned policy; reuse common dates. | Custom bands cover every overdue day exactly once. | Open — full body and callers unverified |
| bad_debts.rs | Preserve write-off and reversal; use obligation identity rather than debtor/day alone. | Two distinct debts on same day remain distinct; retry is idempotent. | Open — full body and callers unverified |
| doubtful_debts.rs | Preserve allowance delta separate from write-off; consume authoritative impairment estimates. | Increase and decrease reconcile without extinguishing debt. | Open — full body and callers unverified |
| balance_sheet.rs | Remove denominator floor in new contract; retain legacy results; verify ratio owner. | Zero denominator explicitly undefined. | Open — full body and callers unverified |
| bank_reconciliation.rs | Preserve posted-only matching and unmatched proof; consume banking evidence. | Unmatched items explain difference exactly. | Open — full body and callers unverified |
| cash_flow.rs | Preserve immutable statements; avoid float conversion at exact money boundary. | Large decimal round trip exact. | Open — full body and callers unverified |
| cash_flow_schedule.rs | Include initial investment under versioned corrected policy; delegate reusable computation. | Initial outflow counted once; legacy output reproducible. | Open — full body and callers unverified |
| cashbook.rs | Replace USD special case with functional currency policy; reconcile status and balance semantics. | Non-USD book and pending entry tested. | Open — full body and callers unverified |
| trading_account.rs | Preserve trading statement semantics; verify reusable margin calculation owner. | Zero sales and cost components explicit. | Open — full body and callers unverified |
| fund_accounting.rs | Distinguish opening balance, current cash and net assets; avoid second fund register. | Receipts and expenses reconcile to ledger. | Open — full body and callers unverified |
| intercompany.rs | Require reciprocal parties, currency or authorized conversion, transaction identity and unique match. | Same-direction and cross-currency equal numbers cannot auto-match. | Open — full body and callers unverified |
| measures.rs | Preserve data-driven measures; delegate generic calculation and query execution. | New measure without consumer code; provenance retained. | Open — full body and callers unverified |
| progress.rs | Preserve arbitrary day windows and provisional disclosure; extend to supported instants. | Reports before close; comparable windows and pending counts. | Open — full body and callers unverified |
| find.rs | Replace fixed fifty-hit cap with resource policy and cursor; preserve book scope. | All authorized hits reachable without leakage. | Open — full body and callers unverified |
| document_currency.rs | Preserve original currency and rate evidence; reuse common currency and authoritative rates. | Missing rate rejected; original and functional values traceable. | Open — full body and callers unverified |
| fx_balances.rs | Preserve unmatched settlements and disclosed proportional allocation; verify shared allocation. | Unmatched receipt never silently applied. | Open — full body and callers unverified |
| expenses.rs | Preserve tax-inclusive treatment and atomic cash/ledger linkage; consume tax facts. | Tax split and cash effect reconcile. | Open — full body and callers unverified |
| opening_balances.rs | Preserve balanced once-only opening and reversal; delegate posting integrity. | Retry one effect; imbalance rejected. | Open — full body and callers unverified |
| stock_adjustments.rs | Consume inventory count and valuation facts; accounting owns recognition only. | Shortage and surplus traceable to count. | Open — full body and callers unverified |
| suspense.rs | Reject unknown correction types in new contract; preserve legacy historical interpretation. | Unsupported type no posting. | Open — full body and callers unverified |
| tax.rs | Preserve ledger-derived totals; use semantic tax roles rather than name heuristics. | Renaming account does not change treatment. | Open — full body and callers unverified |
| tax_ledger.rs | Preserve running movements and payment posting; no independent ledger. | Opening plus movements equals closing. | Open — full body and callers unverified |
| taxes.rs | Preserve dated rates and dependency order; verify taxation/regulatory authority; reject cycles. | Historical rate reproducible; cyclic order rejected. | Open — full body and callers unverified |
| lib.rs | Preserve public module paths and reexports; forbid unsafe code | Workspace callers compile and compatibility tests pass | Open |

No deletion based solely on a design overlap. For each migration capture old signature, callers, valid behavior, target owner, compatibility adapter, historical replay fixture and regression result. Unsafe legacy behavior requires explicit correction and versioned migration, not silent preservation.
