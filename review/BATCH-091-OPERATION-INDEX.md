# Batch 091 operation and acceptance register

43 authored operation contracts, 516 derived synthetic acceptance cases. All NotRun. See [acceptance method](BATCH-091-ACCEPTANCE-METHOD.md), [implementation handoff](BATCH-091-HUSTLE-MIXED-EXPENSE-HANDOFF.md), [source trace](BATCH-091-SOURCE-TRACE.md) and [reconciliation](BATCH-091-RECONCILIATION.md).

## Original receipt and exact allocation

| Authored contract | Acceptance IDs |
|---|---|
| [Original receipt identity](batch-091-operations/split/original-receipt-identity.md) | B091-split-original-receipt-identity-01 through -12 |
| [Exact receipt total](batch-091-operations/split/exact-receipt-total.md) | B091-split-exact-receipt-total-01 through -12 |
| [Dual-use allocation](batch-091-operations/split/dual-use-allocation.md) | B091-split-dual-use-allocation-01 through -12 |
| [Line part allocation](batch-091-operations/split/line-part-allocation.md) | B091-split-line-part-allocation-01 through -12 |
| [Capture offline scope](batch-091-operations/split/capture-offline-scope.md) | B091-split-capture-offline-scope-01 through -12 |
| [Currency policy](batch-091-operations/split/currency-policy.md) | B091-split-currency-policy-01 through -12 |
| [Tax exclusion](batch-091-operations/split/tax-exclusion.md) | B091-split-tax-exclusion-01 through -12 |
| [Late document edit](batch-091-operations/split/late-document-edit.md) | B091-split-late-document-edit-01 through -12 |

## Funding evidence and classification

| Authored contract | Acceptance IDs |
|---|---|
| [Classify paying account](batch-091-operations/payer/classify-paying-account.md) | B091-payer-classify-paying-account-01 through -12 |
| [Business paid proof](batch-091-operations/payer/business-paid-proof.md) | B091-payer-business-paid-proof-01 through -12 |
| [Owner paid proof](batch-091-operations/payer/owner-paid-proof.md) | B091-payer-owner-paid-proof-01 through -12 |
| [Explicit draw profile](batch-091-operations/payer/explicit-draw-profile.md) | B091-payer-explicit-draw-profile-01 through -12 |
| [Contribution profile](batch-091-operations/payer/contribution-profile.md) | B091-payer-contribution-profile-01 through -12 |
| [Duplicate observation collision](batch-091-operations/payer/duplicate-observation-collision.md) | B091-payer-duplicate-observation-collision-01 through -12 |
| [Simultaneous payer candidates](batch-091-operations/payer/simultaneous-payer-candidates.md) | B091-payer-simultaneous-payer-candidates-01 through -12 |
| [Entity type change](batch-091-operations/payer/entity-type-change.md) | B091-payer-entity-type-change-01 through -12 |
| [Reimbursement distinct](batch-091-operations/payer/reimbursement-distinct.md) | B091-payer-reimbursement-distinct-01 through -12 |

## Separate protected posting branches

| Authored contract | Acceptance IDs |
|---|---|
| [Business-funded cash unposted](batch-091-operations/journal/business-funded-cash-unposted.md) | B091-journal-business-funded-cash-unposted-01 through -12 |
| [Cash already in clearing](batch-091-operations/journal/cash-already-in-clearing.md) | B091-journal-cash-already-in-clearing-01 through -12 |
| [Cash already directly classified](batch-091-operations/journal/cash-already-directly-classified.md) | B091-journal-cash-already-directly-classified-01 through -12 |
| [Owner paid posting](batch-091-operations/journal/owner-paid-posting.md) | B091-journal-owner-paid-posting-01 through -12 |
| [Atomic payment capacity](batch-091-operations/journal/atomic-payment-capacity.md) | B091-journal-atomic-payment-capacity-01 through -12 |
| [Period fence ordering](batch-091-operations/journal/period-fence-ordering.md) | B091-journal-period-fence-ordering-01 through -12 |
| [Mixed-use digest replay](batch-091-operations/journal/mixed-use-digest-replay.md) | B091-journal-mixed-use-digest-replay-01 through -12 |
| [Unknown after commit](batch-091-operations/journal/unknown-after-commit.md) | B091-journal-unknown-after-commit-01 through -12 |
| [Reclass without cash](batch-091-operations/journal/reclass-without-cash.md) | B091-journal-reclass-without-cash-01 through -12 |
| [Private source evidence in journal](batch-091-operations/journal/private-source-evidence-in-journal.md) | B091-journal-private-source-evidence-in-journal-01 through -12 |

## Disclosure and private lines

| Authored contract | Acceptance IDs |
|---|---|
| [Business derivative](batch-091-operations/privacy/business-derivative.md) | B091-privacy-business-derivative-01 through -12 |
| [Remainder disclosure](batch-091-operations/privacy/remainder-disclosure.md) | B091-privacy-remainder-disclosure-01 through -12 |
| [Reference hygiene](batch-091-operations/privacy/reference-hygiene.md) | B091-privacy-reference-hygiene-01 through -12 |
| [Separate Personal scope](batch-091-operations/privacy/separate-personal-scope.md) | B091-privacy-separate-personal-scope-01 through -12 |
| [Receipt access after revocation](batch-091-operations/privacy/receipt-access-after-revocation.md) | B091-privacy-receipt-access-after-revocation-01 through -12 |
| [Private dispute](batch-091-operations/privacy/private-dispute.md) | B091-privacy-private-dispute-01 through -12 |
| [Legacy import redaction](batch-091-operations/privacy/legacy-import-redaction.md) | B091-privacy-legacy-import-redaction-01 through -12 |
| [Secure audit minimum](batch-091-operations/privacy/secure-audit-minimum.md) | B091-privacy-secure-audit-minimum-01 through -12 |

## Same-cut views and compatibility

| Authored contract | Acceptance IDs |
|---|---|
| [Posted business-funded cut](batch-091-operations/proof/posted-business-funded-cut.md) | B091-proof-posted-business-funded-cut-01 through -12 |
| [Posted owner-funded cut](batch-091-operations/proof/posted-owner-funded-cut.md) | B091-proof-posted-owner-funded-cut-01 through -12 |
| [Observation-only report](batch-091-operations/proof/observation-only-report.md) | B091-proof-observation-only-report-01 through -12 |
| [Legacy Cashbook status proof](batch-091-operations/proof/legacy-cashbook-status-proof.md) | B091-proof-legacy-cashbook-status-proof-01 through -12 |
| [Legacy Payables guard](batch-091-operations/proof/legacy-payables-guard.md) | B091-proof-legacy-payables-guard-01 through -12 |
| [Comparability](batch-091-operations/proof/comparability.md) | B091-proof-comparability-01 through -12 |
| [Scope preserving migration](batch-091-operations/proof/scope-preserving-migration.md) | B091-proof-scope-preserving-migration-01 through -12 |
| [Release no-transfer proof](batch-091-operations/proof/release-no-transfer-proof.md) | B091-proof-release-no-transfer-proof-01 through -12 |
