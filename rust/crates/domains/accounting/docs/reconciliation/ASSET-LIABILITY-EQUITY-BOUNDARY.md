# Asset Liability Equity Boundary

Batch 013. Pinned repository commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 2400 characters of each design, not complete review. Proposed accounting-side boundary; no upstream modifications authorised.

## Assets

Source: `rust/crates/domains/assets/ASSETS-DESIGN.md`, blob `858d31463377e57feef7cd0d204803349b7303bf`, next offset 2401.

- Domain authority: Asset lifecycle, register and approved schedules.
- Accounting authority: Capitalisation, depreciation recognition, impairment, derecognition.
- Candidate accounting migration surfaces: depreciation, stock_adjustments.
- Required evidence: Asset ID, carrying basis, schedule version, event evidence. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Liabilities

Source: `rust/crates/domains/liabilities/LIABILITIES-DESIGN.md`, blob `98138de81585551ba67c2315772b5b2cda4d46e6`, next offset 2401.

- Domain authority: Obligations, debt schedules, settlement.
- Accounting authority: Recognition, accounting measurement basis and presentation.
- Candidate accounting migration surfaces: accruals, opening_balances.
- Required evidence: Obligation ID, terms, settlement and measurement evidence. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Ownership

Source: `rust/crates/domains/ownership/OWNERSHIP-DESIGN.md`, blob `2629777632ca7f8d1e1322320286073e273033fa`, next offset 2401.

- Domain authority: Ownership rights and effective-dated relationships.
- Accounting authority: Control assessment, consolidation perimeter and NCI treatment.
- Candidate accounting migration surfaces: intercompany, company_accounting.
- Required evidence: Rights, effective dates, ownership graph evidence. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Equity

Source: `rust/crates/domains/equity/EQUITY-DESIGN.md`, blob `36e661a2e3a25693557ef92153e225f5cb91988c`, next offset 2401.

- Domain authority: Capital structure and authorised distributions.
- Accounting authority: Equity classification, reserves and recognition.
- Candidate accounting migration surfaces: company_accounting, year_end_close.
- Required evidence: Capital event, approval, instrument and rights references. These are semantic requirements, not invented upstream API names.
- Acceptance: same approved evidence and policy version produces equivalent accounting intent regardless of consumer; missing or stale evidence yields explicit unresolved outcome; retry cannot duplicate posting; reconcile committed results against authoritative ledger receipt. Preserve historical results and existing public contracts until migration parity is demonstrated.
- Open: full design, overlap and API verification. No transfer or deletion approved.

## Shared constraints

Use Common design contracts for types and generic mathematics, and only admitted Calculations compositions. No local fallback. Domain-specific examples do not imply hardcoded consumer routing. Ledger Services owns ledger reconciliation operations; Accounting owns accounting discrepancy treatment. Domain reconciliation of operational facts remains with its domain.
