# Accounting Common source qualification V — Batch 207

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Eight files retrieved; selected lexical references, not compiler-resolved usage.

## Architecture freeze

Preserve existing Common design byte-for-byte, including 487 canonical contracts, 15 conditional candidates, 20 ownership contracts, 36 decisions and specialist designs. Consumer adaptations belong in Accounting. A missing or unqualified provider is a blocker, not authority to extend Common. No new type, module, dependency or public interface admitted. Preserve Ledger Core authority.

## progress.rs

Path: `rust/crates/domains/accounting/src/progress.rs`

Git blob: `2897593088cd6ecdf41b3c31551d45945e927a63`. Source lines: 25,167,185,246,251,256.

Observed: Money; five parse-error zero substitutions.

Consumer-side acceptance: Propagate existing parse errors or explicitly mark incomplete; test malformed, absent and genuine zero separately.

Status: open; no implementation or Rust execution.

## revenue_recognition.rs

Path: `rust/crates/domains/accounting/src/revenue_recognition.rs`

Git blob: `a32435b6e21d9f6351c3a9052b122ceaac45dd79`. Source lines: 32,93,109,360.

Observed: Money; allocation and recognition declarations.

Consumer-side acceptance: Qualify existing allocation contract before use; test signed conservation, residual and empty obligations; recognition remains Accounting.

Status: open; no implementation or Rust execution.

## standards.rs

Path: `rust/crates/domains/accounting/src/standards.rs`

Git blob: `e9d3c383d375815a9db61c4bd7807cfec0b557d6`. Source lines: 127,148,155,326,453,478,557.

Observed: No explicit Common reference; catalogue and policy declarations.

Consumer-side acceptance: Map reference identifiers and editions to established Common standards design; retain organisation policies; no duplicate foundational registry.

Status: open; no implementation or Rust execution.

## stock_adjustments.rs

Path: `rust/crates/domains/accounting/src/stock_adjustments.rs`

Git blob: `fa4a512e67644b91d6e5783b4fa53255cbba3dcf`. Source lines: 85,173,201,205.

Observed: Money reference after cfg(test).

Consumer-side acceptance: Classify as test-scope lexical evidence; verify exact stock adjustment valuation and indirect production dependencies.

Status: open; no implementation or Rust execution.

## subsidiary_journals.rs

Path: `rust/crates/domains/accounting/src/subsidiary_journals.rs`

Git blob: `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`. Source lines: 41,1452,1467,1540.

Observed: Money; days_between unwrap_or(0).

Consumer-side acceptance: Handle existing optional date result in Accounting; reject invalid date or mark incomplete, distinguish same-day zero.

Status: open; no implementation or Rust execution.

## suspense.rs

Path: `rust/crates/domains/accounting/src/suspense.rs`

Git blob: `ef766f769d4ace2c3a6f911a79f99992d46dc68f`. Source lines: 16,117,219,305.

Observed: Money; suspense interfaces.

Consumer-side acceptance: Test exact signed discrepancy and clearing; retain financial interpretation in Accounting.

Status: open; no implementation or Rust execution.

## tax.rs

Path: `rust/crates/domains/accounting/src/tax.rs`

Git blob: `62479f069a132fc60c5c02c1f303a3ba22b73c78`. Source lines: 12,53,116,117.

Observed: Money; absent debit/credit map defaults.

Consumer-side acceptance: Qualify completeness before accepting absent map entries as zero; test genuine empty aggregate and malformed evidence separately.

Status: open; no implementation or Rust execution.

## tax_ledger.rs

Path: `rust/crates/domains/accounting/src/tax_ledger.rs`

Git blob: `6dd7bab7151b1687656b7060d1582df4a88effe6`. Source lines: 21,124,321.

Observed: Money; tax ledger and settlement interfaces.

Consumer-side acceptance: Test exact signed settlement and residual; preserve domain and Ledger Core authority.

Status: open; no implementation or Rust execution.

## Safe migration protocol

Resolve existing provider contract and verify implementation availability; preserve legacy interfaces until consumer regression evidence exists; adapt consumer error handling, validate inputs before mutation, preserve historical bytes, and test exact values and invalid evidence. If provider unavailable, stop affected cutover and record blocker for separate approval. No redesign of Common. Reporting remains independent of mandatory period closure. Accounting modules inspected 40/43; cumulative consumer files retrieved 52.
