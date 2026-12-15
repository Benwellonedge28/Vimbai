# Financial Operations Boundary

Batch 014. Pinned repository commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: characters 1–2200 of each design, not full contract review. Proposed accounting-side reconciliation only.

## Banking

Source: `rust/crates/domains/banking/BANKING-DESIGN.md`, blob `0b4cd0f1f126b32b5287fe4bf876e350994147c8`.

- Domain evidence: Bank statements, account references and observed transactions.
- Accounting boundary: Recognise cash effects and decide corrections; delegate matching to Ledger Services.
- Acceptance vector: Duplicate feeds do not double-post; unmatched observations remain unresolved.
- Status: preliminary; verify complete contracts, compatibility and authoritative API availability before migration.

## Treasury

Source: `rust/crates/domains/treasury/TREASURY-DESIGN.md`, blob `01d7d8a63e57342b4b0e9811d26d98b80eb267f7`.

- Domain evidence: Funding terms, liquidity and FX exposure evidence.
- Accounting boundary: Recognise financing, interest and FX effects under policy.
- Acceptance vector: Forecasts never become committed balances; missing rates block measurement.
- Status: preliminary; verify complete contracts, compatibility and authoritative API availability before migration.

## Payments

Source: `rust/crates/domains/payments/PAYMENTS-DESIGN.md`, blob `712d565882a241b062a3b357d54350560270e8d7`.

- Domain evidence: Payment observations, settlement references and evidence.
- Accounting boundary: Recognise settlement only with sufficient evidence; no custody or transfers.
- Acceptance vector: Pending, failed and duplicate payment observations do not falsely settle obligations.
- Status: preliminary; verify complete contracts, compatibility and authoritative API availability before migration.

## Investment

Source: `rust/crates/domains/investment/INVESTMENT-DESIGN.md`, blob `2ca77d45258da21df05ac1e796b904defad665e5`.

- Domain evidence: Investment positions, transactions and mandate evidence.
- Accounting boundary: Determine recognition, measurement basis and derecognition; delegate valuation.
- Acceptance vector: Unrealised and realised effects remain distinct; no portfolio management duplication.
- Status: preliminary; verify complete contracts, compatibility and authoritative API availability before migration.

## Shared contract
Use canonical Common economic events and references, explicit evidence revisions, policy versions, book scope and effective dates. Return typed missing-evidence or unsupported-treatment outcomes. No consumer-name dispatch. Use existing ledger execution path and durable receipt; no independent balance authority. Preserve existing interfaces until parity and migration are verified. No upstream Rust inspection or modification in this batch.
