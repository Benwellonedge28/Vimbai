# Payroll Tax Trade Boundary

Batch 013. Pinned repository commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 2400 characters of each design, not complete review. Proposed accounting-side boundary; no upstream modifications authorised.

## Payroll

Source: `rust/crates/domains/payroll/PAYROLL-DESIGN.md`, blob `47c06a56f7e0927b66106b750a06b727830d8f19`, next offset 2401.

- Domain authority: Approved payroll results and payroll administration.
- Accounting authority: Expense, accrual and liability recognition.
- Candidate accounting migration surfaces: payroll.
- Required evidence: Run ID, revision, approved gross and deductions. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Taxation

Source: `rust/crates/domains/taxation/TAXATION-DESIGN.md`, blob `5bdce5413d029717917a7c29f3d563e775143573`, next offset 2401.

- Domain authority: Tax determination and statutory obligations.
- Accounting authority: Current/deferred tax recognition and disclosure.
- Candidate accounting migration surfaces: tax, taxes, tax_ledger.
- Required evidence: Assessment, rule version, tax basis and effective date. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Receivables

Source: `rust/crates/domains/receivables/RECEIVABLES-DESIGN.md`, blob `eb4f0caa874204c02107e1d60c26ed81f15d1dd4`, next offset 2401.

- Domain authority: Debtor administration, collection and settlement allocation.
- Accounting authority: Recognition, impairment policy and write-off.
- Candidate accounting migration surfaces: aged_receivables, bad_debts, doubtful_debts.
- Required evidence: Claim, settlement allocation, credit evidence. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Payables

Source: `rust/crates/domains/payables/PAYABLES-DESIGN.md`, blob `7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1`, next offset 2401.

- Domain authority: Creditor administration and expense claims.
- Accounting authority: Payable recognition, accrual and derecognition.
- Candidate accounting migration surfaces: aged_payables, expenses.
- Required evidence: Obligation, approval, settlement allocation. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Shared constraints

Use Common design contracts for types and generic mathematics, and only admitted Calculations compositions. No local fallback. Domain-specific examples do not imply hardcoded consumer routing. Ledger Services owns ledger reconciliation operations; Accounting owns accounting discrepancy treatment. Domain reconciliation of operational facts remains with its domain.
