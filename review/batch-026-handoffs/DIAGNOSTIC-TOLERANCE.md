# DIAGNOSTIC-TOLERANCE

**Status:** Proposed / NotRun.

## Source declarations

- [ledger-services/integrity--check_balance](../batch-026-api/ledger-services/integrity--check_balance.md)
- [ledger-core/double_entry--validate_exact_lines](../batch-026-api/ledger-core/double_entry--validate_exact_lines.md)

## Required boundary

Retain administrator tolerance only in the diagnostic report with its origin and inputs; strict posting validates independently.

## Independent acceptance evidence

Show the same amount can satisfy diagnostic threshold and fail exact posting. The diagnostic record must not carry a commit-success label. Record the named build/profile, scope, before/after owner state and exact linking evidence; no expectation is a test result. Safe Rust only.
