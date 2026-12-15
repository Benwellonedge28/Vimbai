# Ledger execution detailed reconciliation 041

Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Accounting src/ledger_book.rs blob b731637df0705af6ef46e90deb17a36e310a53f0 and src/subsidiary_journals.rs blob 2ec9182d9e74ad57acaba8532a9bb11b6a430ba0; characters 65001–75000 each. The latter includes the beginning of existing tests; tests were not executed.

## General ledger
Preserve exact opening, debit, credit, running and closing balances, posted-only movements and no-start semantics. account_ledger repeatedly scans the supplied snapshot; general_ledger_from repeats this per chart account. Delegate indexed movement retrieval and canonical aggregation to Ledger Services, with resource-aware streaming and explicit completeness. Accounting owns classification and presentation semantics. Separate chart and journal reads in legacy general_ledger and trial_balance require a single authorised snapshot with chart revision, effective interval and recording watermark. Reject invalid or reversed date ranges via declared Common contracts. Stable ordering must include authoritative sequence and line identity after effective time. A filtered single-account report is not proof of whole-book balance; label its scope. Missing historical chart accounts must be surfaced, not omitted.

## Trial balance
Preserve abnormal balances in the opposite column and exact equality checks. Do not infer completeness from equality: omitted balanced pairs can still yield equal totals. Use Ledger Services canonical trial balance and retain compatibility response fields. No new balance engine.

## Inventory and fixed assets
inventory_ledger delegates to ledger_report but repeats movement totals, rounds to two decimals and identifies inventory by English names or a supplied name that may not be a canonical account number. Resolve validated account purposes and aggregate all relevant accounts without double counting. Debits/credits are value movements, not necessarily physical stock receipts/issues. Inventory owns quantities, item identities and low-stock facts; missing quantity evidence is unavailable, not zero. Adjustment item counts must be labelled as such. Missing inventory account is distinct from a confirmed zero balance. Assets owns register and lifecycle; accounting recognition determines inclusion. Non-active does not imply disposed. Preserve historical snapshot dates and exact values; apply rounding only under explicit presentation policy. Existing foreign sale/return test begins in this excerpt; preserve its currency conversion intent while independently correcting tax and return policy.

## Acceptance
Use authoritative snapshot references, exact Money, stable ordering, scope/completeness markers, policy revision and evidence references. No consumer-specific dispatch. No Common or Calculations Rust inspected; no upstream changes. Adapter guarantees and executable tests remain unverified.
