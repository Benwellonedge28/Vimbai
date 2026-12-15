# Ledger execution detailed reconciliation 047

Evidence: pinned commit 2d52888d0b9532e0b9586e251aad44dc9bfca575; accounting/src/ledger_book.rs blob b731637df0705af6ef46e90deb17a36e310a53f0, characters 125001–134226, EOF. Test definitions inspected, not executed.

## Decisions
- Preserve account deletion refusal when journal lines exist; require atomic reference checks across complete history, including concurrent append. Prefer retirement with stable identity. Account creation uniqueness must be enforced at commit, not merely preflight.
- Preserve posted entry immutability and draft deletion; distinguish authoritative commitment from caller status. Draft deletion must compare expected revision and cannot race successfully with promotion.
- Preserve predecessor linkage, genesis verification, legacy float stamp verification and tamper detection. Delegate canonical integrity algorithms to Ledger Core and proof retrieval to Ledger Services. Legacy verification is read-only; never use float encoding for new commitments. A valid hash alone does not establish balanced accounting or authorization: the single-entry verification fixture contains only one debit line.
- Existing reference uniqueness test is consumer-specific and its comment calls Payroll outside the checked set although earlier source lists Payroll. The fixture also changes source_module relative to the stored Invoicing entry; it does not establish same-source duplicate behavior for Payroll. Correct the test and replace named-module dispatch with scoped operation identity and economic recognition identity. Human references are not globally unique. Bind request fingerprint and authoritative receipt; identical retries resolve existing outcome, conflicting payloads fail, unknown outcomes remain unresolved until authoritative lookup.
- Preserve rejection of accounts outside the book; verify tenant, book, account revision and authorization at execution. No independent financial store or hash engine in Accounting.

## Verification status
Both major source files reached EOF in sequential review; remaining modules have excerpt coverage only. No Common or Calculations Rust files read. No repository changes or executable tests. Adapter atomicity and original master design consolidation remain open.
