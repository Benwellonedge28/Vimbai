# Batch 114 explicitly specified readiness cases

46 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, scoped purchasing, cash and obligation evidence, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B114-01-A | [Match late supplier bill without charging the estimate twice](../rust/crates/domains/accounting/src/accruals.rs.md) | P1 estimate90 then P2 reversal90 and separately posted bill100 produces P2 incremental expense10 and AP100. |
| B114-01-B | [Match late supplier bill without charging the estimate twice](../rust/crates/domains/accounting/src/accruals.rs.md) | Lost reply after reversal returns original receipt, not a second reversal and no changed prior close. |
| B114-02-A | [Separate Book cash effect from allocation and reversal](../rust/crates/domains/accounting/src/cashbook.rs.md) | Opening100 plus pending debit30 produces legacy stored130 and posted close100, not an inconsistency to auto-fix. |
| B114-02-B | [Separate Book cash effect from allocation and reversal](../rust/crates/domains/accounting/src/cashbook.rs.md) | Posted cash out30 without verified bill allocation keeps AP unchanged. |
| B114-03-A | [Bind vendor journal to source and selected period](../rust/crates/domains/accounting/src/ledger_book.rs.md) | P2 accepted bill produces matching one posted effect and immutable source identity. |
| B114-03-B | [Bind vendor journal to source and selected period](../rust/crates/domains/accounting/src/ledger_book.rs.md) | Period closes before commit, resulting in no durable payable or linked bill effect from attempt. |
| B114-04-A | [Do not turn period-end vendor revaluation into cash settlement](../rust/crates/domains/accounting/src/fx_revaluation.rs.md) | EUR100 originally carried USD120 revalues to USD130 on approved rate with no cash movement. |
| B114-04-B | [Do not turn period-end vendor revaluation into cash settlement](../rust/crates/domains/accounting/src/fx_revaluation.rs.md) | Attempt with unsupported missing quote or closed period yields no qualified effect. |
| B114-05-A | [Keep shared purchase custody separate from membership admission](../rust/crates/adapters/database/src/shared.rs.md) | Eligible member reads scoped shared receipt under current grant. |
| B114-05-B | [Keep shared purchase custody separate from membership admission](../rust/crates/adapters/database/src/shared.rs.md) | Different Book with same vendor display reference cannot read or change original record. |
| B114-06-A | [Keep vendor original amount and observed exact quote](../rust/crates/common/src/document_money.rs.md) | EUR100 with stated exact 1.20 USD/EUR freezes original USD120 carrying basis. |
| B114-06-B | [Keep vendor original amount and observed exact quote](../rust/crates/common/src/document_money.rs.md) | Numeric legacy rate may display compatibility result but cannot qualify exact transport in protected profile. |
| B114-07-A | [Distinguish paid expense and vendor obligation](../rust/crates/domains/accounting/src/expenses.rs.md) | Unpaid qualified USD15 expense creates liability only. |
| B114-07-B | [Distinguish paid expense and vendor obligation](../rust/crates/domains/accounting/src/expenses.rs.md) | Paid USD15 plus accepted owner cash leg links same observed event once and no new external payment. |
| B114-08-A | [Treat purchase-return compatibility signs as historical](../rust/crates/domains/accounting/src/subsidiary_journals.rs.md) | Qualified USD20 vendor credit against USD100 open leaves USD80 without inferred cash movement. |
| B114-08-B | [Treat purchase-return compatibility signs as historical](../rust/crates/domains/accounting/src/subsidiary_journals.rs.md) | Legacy purchase-return record remains as historical but cannot qualify using sign assumptions opposed to its actual recorded journal. |
| B114-09-A | [Keep observed discount separate from payable movement](../rust/crates/domains/payables/src/purchases_ledger.rs.md) | Invoice USD100 and qualified applied USD30 leaves USD70. |
| B114-09-B | [Keep observed discount separate from payable movement](../rust/crates/domains/payables/src/purchases_ledger.rs.md) | Legacy discount USD10 with no movement cannot masquerade as posted debit note. |
| B114-10-A | [Do not infer supplier debt from staff approval](../rust/crates/domains/payables/src/expenses.rs.md) | Pending staff claim USD15 never enters qualified supplier aging. |
| B114-10-B | [Do not infer supplier debt from staff approval](../rust/crates/domains/payables/src/expenses.rs.md) | Approved expense15 and bill15 must be independently resolved by original identity. |
| B114-11-A | [Distinguish inferred legacy aging and posted application](../rust/crates/domains/accounting/src/aged_payables.rs.md) | Unlinked USD30 can allocate in legacy report but not reduce protected AP absent qualified application. |
| B114-11-B | [Distinguish inferred legacy aging and posted application](../rust/crates/domains/accounting/src/aged_payables.rs.md) | Verified overpayment120 on bill100 preserves excess20 on that same supplier independently. |
| B114-12-A | [Pin original due date and rule version](../rust/crates/domains/accounting/src/ageing.rs.md) | Due date equal to as-of is not overdue. |
| B114-12-B | [Pin original due date and rule version](../rust/crates/domains/accounting/src/ageing.rs.md) | New band policy changes only new report, never previous snapshot. |
| B114-13-A | [Bank match does not select a supplier bill](../rust/crates/domains/accounting/src/bank_reconciliation.rs.md) | Valid bank match with two candidate equal bills leaves application pending. |
| B114-13-B | [Bank match does not select a supplier bill](../rust/crates/domains/accounting/src/bank_reconciliation.rs.md) | Pending cash leg with same ref/amount cannot satisfy qualifying posted match. |
| B114-14-A | [Preserve invoice register money beside Book carrying basis](../rust/crates/domains/accounting/src/document_currency.rs.md) | EUR100 at1.20 keeps EUR100 original and USD120 carrying. |
| B114-14-B | [Preserve invoice register money beside Book carrying basis](../rust/crates/domains/accounting/src/document_currency.rs.md) | New quote does not rewrite USD120 original basis. |
| B114-15-A | [Bind realized vendor FX to qualified settlement](../rust/crates/domains/accounting/src/fx_settlement.rs.md) | Eligible full payable carried120 and actual Book cash110 yields gain10 once under fixture policy. |
| B114-15-B | [Bind realized vendor FX to qualified settlement](../rust/crates/domains/accounting/src/fx_settlement.rs.md) | Observation110 without application and owner receipt does not settle or realize FX. |
| B114-16-A | [Qualify purchase lots before valuation](../rust/crates/domains/assets/src/inventory.rs.md) | Replay both eligible lots retains exact quantities and prices. |
| B114-16-B | [Qualify purchase lots before valuation](../rust/crates/domains/assets/src/inventory.rs.md) | Unreleased quarantine cannot silently move to sellable valuation. |
| B114-17-A | [Disclose incomplete schedule and estimate assumptions](../rust/crates/domains/assets/src/fixed_assets.rs.md) | 11-asset fixture keeps 11 in summary, with 10 legacy-schedule entries explicitly labeled partial. |
| B114-17-B | [Disclose incomplete schedule and estimate assumptions](../rust/crates/domains/assets/src/fixed_assets.rs.md) | Unknown/zero qualified basis does not infer zero procurement need. |
| B114-18-A | [Commissioning is separate from receiving asset](../rust/crates/domains/assets/src/fixed_assets_register.rs.md) | Eligible approved receipt plus separately evidenced commissioning links once. |
| B114-18-B | [Commissioning is separate from receiving asset](../rust/crates/domains/assets/src/fixed_assets_register.rs.md) | Conflict on same capitalization identity preserves original basis and schedules. |
| B114-19-A | [Keep historical schedule and regenerated view separate](../rust/crates/domains/assets/src/asset_schedule.rs.md) | Historic read returns original cut and aliases with no writes on protected path. |
| B114-19-B | [Keep historical schedule and regenerated view separate](../rust/crates/domains/assets/src/asset_schedule.rs.md) | Explicit new generation attaches successor only under new scope/evidence. |
| B114-20-A | [Calculate candidate without asserting recognition](../rust/crates/domains/assets/src/depreciation.rs.md) | Complete identified basis computes reproducible result with no posting. |
| B114-20-B | [Calculate candidate without asserting recognition](../rust/crates/domains/assets/src/depreciation.rs.md) | Supplier invoice lacking commissioning cannot qualify DepreciationStarted. |
| B114-21-A | [Preserve acquisition through disposal lineage](../rust/crates/domains/assets/src/disposal_account.rs.md) | Two assets with same short prefix dispose under distinct stable identities. |
| B114-21-B | [Preserve acquisition through disposal lineage](../rust/crates/domains/assets/src/disposal_account.rs.md) | Proceeds equal NBV yields zero difference classification without proving external cash. |
| B114-22-A | [Keep amortized rights and termination separate](../rust/crates/domains/assets/src/intangible_assets.rs.md) | Rights with zero book residual retain original contract reference. |
| B114-22-B | [Keep amortized rights and termination separate](../rust/crates/domains/assets/src/intangible_assets.rs.md) | Termination needs independent evidence even after last schedule release. |
| B114-23-A | [Do not certify modeled property proceeds as actual](../rust/crates/domains/assets/src/investment_property.rs.md) | Cost-based multiplier example remains forecast. |
| B114-23-B | [Do not certify modeled property proceeds as actual](../rust/crates/domains/assets/src/investment_property.rs.md) | Qualified observed disposal creates separate historical result without overwriting model run. |
