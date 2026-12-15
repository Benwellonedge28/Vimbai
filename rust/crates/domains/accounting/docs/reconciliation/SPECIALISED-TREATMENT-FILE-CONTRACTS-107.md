# Specialised treatment file contracts — 107

Proposed logical modules, not implemented code or verified API signatures. All files return decisions to the shared engine; only engine/posting_intent.rs constructs the canonical intent. No consumer-specific dispatch, direct ledger writes, duplicated numerical methods or independent balances. Legacy source names below are migration anchors, not proof of complete function mapping.

`src/treatments/mod.rs` exports admitted treatment interfaces only.

## src/treatments/accruals.rs
- Legacy anchors: accruals.rs.
- Inputs: coverage, obligation evidence, prior recognition; explicit scope, policy revision and recognition identity.
- Output: incremental accrual or reversal intent, provenance and unresolved prerequisites.
- Delegation: calendar and financial math; verify declared interfaces before implementation.
- Acceptance: Repeated occurrence does not recognise twice; reversal links original.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/revenue.rs
- Legacy anchors: revenue_recognition.rs.
- Inputs: contract rights, performance evidence, allocated consideration; explicit scope, policy revision and recognition identity.
- Output: recognition or deferral intent, provenance and unresolved prerequisites.
- Delegation: contracts and financial math; verify declared interfaces before implementation.
- Acceptance: Invoice alone cannot establish performance; partial fulfilment retains residual.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/receivables.rs
- Legacy anchors: aged_receivables.rs; bad_debts.rs; doubtful_debts.rs.
- Inputs: recognised exposure, settlement and impairment evidence; explicit scope, policy revision and recognition identity.
- Output: carrying amount treatment and impairment intent, provenance and unresolved prerequisites.
- Delegation: Receivables facts, ledger snapshot, valuation; verify declared interfaces before implementation.
- Acceptance: Credit balance remains visible; missing exposure cannot become zero.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/payables.rs
- Legacy anchors: aged_payables.rs.
- Inputs: obligation, settlement and modification evidence; explicit scope, policy revision and recognition identity.
- Output: liability recognition or extinguishment intent, provenance and unresolved prerequisites.
- Delegation: Payables facts and ledger snapshot; verify declared interfaces before implementation.
- Acceptance: Purchase order alone does not establish liability.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/cash.rs
- Legacy anchors: cashbook.rs; bookkeeping.rs; bank_reconciliation.rs.
- Inputs: cash movement evidence, original effects, account roles; explicit scope, policy revision and recognition identity.
- Output: cash classification or correction intent, provenance and unresolved prerequisites.
- Delegation: Banking facts and Ledger Services matching; verify declared interfaces before implementation.
- Acceptance: Internal transfer conserves aggregate cash and creates no income.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/assets.rs
- Legacy anchors: depreciation.rs.
- Inputs: asset condition, useful life policy, carrying amount; explicit scope, policy revision and recognition identity.
- Output: capitalisation, depreciation or disposal treatment, provenance and unresolved prerequisites.
- Delegation: Assets facts, Common valuation and financial math; verify declared interfaces before implementation.
- Acceptance: Fully depreciated asset is not automatically disposed.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/inventory.rs
- Legacy anchors: stock_adjustments.rs; trading_account.rs.
- Inputs: inventory movement, cost and recoverability evidence; explicit scope, policy revision and recognition identity.
- Output: inventory recognition, expense or write-down intent, provenance and unresolved prerequisites.
- Delegation: Inventory and Costing facts, valuation; verify declared interfaces before implementation.
- Acceptance: Return uses original cost evidence, not arbitrary current price.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/expenses.rs
- Legacy anchors: expenses.rs; accruals.rs.
- Inputs: consumption, payment, coverage and eligibility evidence; explicit scope, policy revision and recognition identity.
- Output: expense, prepayment or release intent, provenance and unresolved prerequisites.
- Delegation: Common calendar and financial math; verify declared interfaces before implementation.
- Acceptance: Payment and expense dates can differ without duplicate cash effects.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/foreign_currency.rs
- Legacy anchors: exchange.rs; fx_balances.rs; fx_revaluation.rs; fx_settlement.rs; document_currency.rs.
- Inputs: currency roles, monetary status, rate evidence and prior carrying amount; explicit scope, policy revision and recognition identity.
- Output: translation, settlement or remeasurement treatment, provenance and unresolved prerequisites.
- Delegation: Common currency and market data; verify declared interfaces before implementation.
- Acceptance: Missing rate blocks treatment; exchange-only adjustment creates no second cash movement.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/tax.rs
- Legacy anchors: tax.rs; taxes.rs; tax_ledger.rs.
- Inputs: authoritative tax determination and agency/principal evidence; explicit scope, policy revision and recognition identity.
- Output: tax asset, liability or expense treatment, provenance and unresolved prerequisites.
- Delegation: Taxation and Regulatory evidence; verify declared interfaces before implementation.
- Acceptance: Agency tax excluded from revenue; no statutory rate selection here.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/employee_benefits.rs
- Legacy anchors: payroll.rs.
- Inputs: approved payroll and benefit obligations; explicit scope, policy revision and recognition identity.
- Output: expense, liability and settlement treatment, provenance and unresolved prerequisites.
- Delegation: Payroll, Pensions and Common actuarial; verify declared interfaces before implementation.
- Acceptance: Payroll approval does not establish payment.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/equity.rs
- Legacy anchors: company_accounting.rs.
- Inputs: capital rights, distributions and authorisation evidence; explicit scope, policy revision and recognition identity.
- Output: equity classification and movement intent, provenance and unresolved prerequisites.
- Delegation: Ownership and Equity facts; verify declared interfaces before implementation.
- Acceptance: Dividend declaration and settlement distinct; no fixed withholding.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/corrections.rs
- Legacy anchors: suspense.rs; opening_balances.rs; year_end_close.rs.
- Inputs: original effects, intended effects and approved correction basis; explicit scope, policy revision and recognition identity.
- Output: linked adjustment or opening/closing intent, provenance and unresolved prerequisites.
- Delegation: Ledger Core validation and Ledger Services evidence; verify declared interfaces before implementation.
- Acceptance: Unknown original effect blocks correction; no balancing plug.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/financial_instruments.rs
- Legacy anchors: standards.rs.
- Inputs: contractual terms, classification evidence and measurement basis; explicit scope, policy revision and recognition identity.
- Output: recognition, impairment and presentation treatment, provenance and unresolved prerequisites.
- Delegation: Common financial instruments and valuation; verify declared interfaces before implementation.
- Acceptance: Model result is not automatic recognition; missing classification blocks decision.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/leases.rs
- Legacy anchors: standards.rs.
- Inputs: contract rights, lease term and policy evidence; explicit scope, policy revision and recognition identity.
- Output: lease recognition and modification treatment, provenance and unresolved prerequisites.
- Delegation: Common contracts, valuation and financial math; verify declared interfaces before implementation.
- Acceptance: Modification preserves prior history and distinguishes remeasurement.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/provisions.rs
- Legacy anchors: standards.rs.
- Inputs: obligation evidence, uncertainty and measurement basis; explicit scope, policy revision and recognition identity.
- Output: provision recognition, revision or disclosure decision, provenance and unresolved prerequisites.
- Delegation: Common valuation and statistics; verify declared interfaces before implementation.
- Acceptance: Possible obligation does not automatically become recognised liability.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/business_combinations.rs
- Legacy anchors: intercompany.rs; company_accounting.rs.
- Inputs: control date, consideration, identifiable positions and ownership evidence; explicit scope, policy revision and recognition identity.
- Output: acquisition treatment and goodwill or bargain assessment, provenance and unresolved prerequisites.
- Delegation: Common valuation; perspectives/consolidation.rs; verify declared interfaces before implementation.
- Acceptance: Negative residual requires reassessment before income recognition.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.

## src/treatments/specialised.rs
- Legacy anchors: fund_accounting.rs; standards.rs.
- Inputs: framework-specific economic evidence and approved treatment descriptor; explicit scope, policy revision and recognition identity.
- Output: shared engine treatment or explicit unsupported outcome, provenance and unresolved prerequisites.
- Delegation: Common standards and Regulatory evidence; verify declared interfaces before implementation.
- Acceptance: Unknown framework cannot silently default to IFRS.
- Failure: typed unsupported, incomplete or conflicting evidence; no financial side effect.
