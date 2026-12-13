# Batch 202 — Ledger Services Common source qualification

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Five complete module files retrieved; lexical references and selected public declarations inspected, not compiler-resolved calls.

| File under rust/crates/kernel/ledger-services/src | Git blob | Observed evidence |
|---|---|---|
| accounts.rs | 0c1095bf4a6a1afec5b743d2c035939508cac752 | No explicit Common reference; account_named line 26, account_for_purpose 43, account_name 101 |
| control_account.rs | 1394db2749f4ea1afa54514260ba437fffc2a7bd | Money import 22; reconciliation_summary 202; stored variance error replaced by Money::zero at 226 |
| double_entry.rs | 3f89c2cd775d69d1e962edc0f2ae17e98a1e3 | Money import 28; validate_entry 144; calculate_entry 204; analyze_transaction 428 |
| integrity.rs | 9dc421edf3b35635b1f1b3f1f19687354086fcb4 | sha256_hex import 21, Money 22; check_balance 40, check_hash 81, check_completeness 120 |
| state_machine.rs | d190edff79aeff396e4b1fb5537d848d532a2e98 | No explicit Common reference; allowed_from 34, transition 88, history 137 |

## Proposed compatibility and acceptance contracts

- Control account: distinguish valid zero, missing and malformed variance. Strict aggregation must return incomplete evidence or typed error, never silently count failed parsing as zero. Test a mixed valid and malformed record set, signed variances and exact forty-digit amounts. Ledger Services owns reconciliation policy; Common owns Money and foundational errors.
- Double entry: preserve root Money identity and exact arithmetic; test one-quantum differences, large signed values and explicit rounding boundaries. Account rules, templates and posting remain outside Common. No claim that existing validation passes.
- Integrity: preserve sha256_hex output for identical bytes, including empty input and streaming chunk boundaries. Test historical digest fixtures without rewriting them. Common owns generic digest, not journal framing or integrity report decisions. Missing evidence must not be represented as a successful check.
- Accounts: no new Common dependency proposed; test existing selection semantics before any indirect migration. Account lookup and persistence remain Ledger Services and Store responsibilities.
- State machine: no new Common dependency proposed; preserve transition authority, reject invalid transitions without mutation; temporal or identifier migration requires actual call-site evidence.

## Admission

No reverse Common dependency on Ledger Services or Ledger Core. Preserve existing public Money and hash paths. Resolve actual calls, feature/target variants, tests and indirect Store dependencies with Rust tooling before migration. Record source digest, fixture edition, command, result and reviewer. G2, G5 and G7 remain open. No Rust tests executed; no source changes. Next inspect Accounting modules in bounded groups using actual paths.
