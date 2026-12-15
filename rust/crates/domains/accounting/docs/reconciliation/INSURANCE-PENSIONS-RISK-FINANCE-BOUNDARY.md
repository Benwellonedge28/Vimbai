# Insurance Pensions Risk Finance Boundary

Baseline: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Design-only evidence: first 2400 characters of each domain design. Proposed reconciliation; full contracts and executable conformance pending. No Common or Calculations Rust source read.

## Insurance

Evidence: `rust/crates/domains/insurance/INSURANCE-DESIGN.md`, Git blob `d21c500615293ccf9dfa48a72ca464d02faf185c`.

- Domain authority: Policy, coverage, premium, claim and reinsurance lifecycle.
- Accounting authority: Recognise insurance contracts, service results and obligations.
- Required evidence: Contract grouping, coverage dates, approved actuarial measurements, claims and cash evidence.
- Acceptance: Distinguish insurer and policyholder; never infer coverage or duplicate actuarial models.
- Integration: consumer-neutral evidence references, explicit policy version and effective/recording dates; missing or ambiguous evidence produces a typed unresolved decision, not a fabricated posting. Delegate canonical mathematics and ledger integrity. Preserve existing public capabilities until migration and parity are proven.

## Pensions

Evidence: `rust/crates/domains/pensions/PENSIONS-DESIGN.md`, Git blob `5f4adb84c24a38dbf6be545db8445ed11b61952e`.

- Domain authority: Scheme administration, entitlements and contributions.
- Accounting authority: Recognise pension assets, obligations, expense and remeasurement.
- Required evidence: Scheme terms, contribution evidence, actuarial result and plan asset valuation.
- Acceptance: Distinguish defined contribution and benefit arrangements; preserve assumptions and measurement date.
- Integration: consumer-neutral evidence references, explicit policy version and effective/recording dates; missing or ambiguous evidence produces a typed unresolved decision, not a fabricated posting. Delegate canonical mathematics and ledger integrity. Preserve existing public capabilities until migration and parity are proven.

## Risk

Evidence: `rust/crates/domains/risk/RISK-DESIGN.md`, Git blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`.

- Domain authority: Risk lifecycle, exposures and mitigation.
- Accounting authority: Determine accounting consequences of uncertainty.
- Required evidence: Exposure assessment, scenarios, evidence and effective dates.
- Acceptance: Risk score alone never authorises impairment or posting.
- Integration: consumer-neutral evidence references, explicit policy version and effective/recording dates; missing or ambiguous evidence produces a typed unresolved decision, not a fabricated posting. Delegate canonical mathematics and ledger integrity. Preserve existing public capabilities until migration and parity are proven.

## Finance

Evidence: `rust/crates/domains/finance/FINANCE-DESIGN.md`, Git blob `b81c4ea0fafdb19fec38fec51fa3865578b8b903`.

- Domain authority: Planning and decision support.
- Accounting authority: Provide recognised financial positions and performance.
- Required evidence: Scenario identity, assumptions and committed snapshot references.
- Acceptance: Projected results remain separate from committed balances.
- Integration: consumer-neutral evidence references, explicit policy version and effective/recording dates; missing or ambiguous evidence produces a typed unresolved decision, not a fabricated posting. Delegate canonical mathematics and ledger integrity. Preserve existing public capabilities until migration and parity are proven.
