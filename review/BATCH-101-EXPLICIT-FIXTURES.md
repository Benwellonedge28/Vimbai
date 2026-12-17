# Batch 101 explicitly specified readiness cases

40 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, exact backend/feature policy, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B101-01-A | [Exact amount admission](../rust/crates/common/src/money.rs.md) | USD12.345 refuses before journal submission. |
| B101-01-B | [Exact amount admission](../rust/crates/common/src/money.rs.md) | A value beyond 15 significant digits round-trips under exact supported policy. |
| B101-02-A | [Pure scoped balance check](../rust/crates/kernel/ledger-core/src/double_entry.rs.md) | Debit .10+.20 equals credit .30. |
| B101-02-B | [Pure scoped balance check](../rust/crates/kernel/ledger-core/src/double_entry.rs.md) | A one-minor-unit difference and unsupported currency mix both fail before effects. |
| B101-03-A | [Proof versus authenticity](../rust/crates/kernel/ledger-core/src/hash_chain.rs.md) | One-character mutation changes verified chain result. |
| B101-03-B | [Proof versus authenticity](../rust/crates/kernel/ledger-core/src/hash_chain.rs.md) | Identical prefix with missing final entry cannot pass a full-cut proof. |
| B101-04-A | [Exact immutable contra](../rust/crates/kernel/ledger-core/src/reversal.rs.md) | Original Dr12.34/Cr12.34 reverses with both original amounts and swapped sides. |
| B101-04-B | [Exact immutable contra](../rust/crates/kernel/ledger-core/src/reversal.rs.md) | A .01 change or unrelated Book is refused; no stored update. |
| B101-05-A | [Kernel export and effect boundary](../rust/crates/kernel/ledger-core/src/lib.rs.md) | Existing exact validator imports compile on candidate. |
| B101-05-B | [Kernel export and effect boundary](../rust/crates/kernel/ledger-core/src/lib.rs.md) | A correct validated plan with no writer receipt stays unposted. |
| B101-06-A | [Service result and authoritative posting](../rust/crates/kernel/ledger-services/src/double_entry.rs.md) | Crash precommit gives no lines or receipt. |
| B101-06-B | [Service result and authoritative posting](../rust/crates/kernel/ledger-services/src/double_entry.rs.md) | After commit response loss resolves original receipt without new journal. |
| B101-07-A | [Document state is not a journal effect](../rust/crates/kernel/ledger-services/src/state_machine.rs.md) | A valid nonfinancial transition adds one history entry. |
| B101-07-B | [Document state is not a journal effect](../rust/crates/kernel/ledger-services/src/state_machine.rs.md) | Same state text/correct amount without Ledger receipt leaves financial posting Unknown or NotRequested. |
| B101-08-A | [Integrity as partial evidence](../rust/crates/kernel/ledger-services/src/integrity.rs.md) | Complete fixture matches expected sequence and exact totals. |
| B101-08-B | [Integrity as partial evidence](../rust/crates/kernel/ledger-services/src/integrity.rs.md) | Prune one shard while retaining same rounded total, and refuse completeness. |
| B101-09-A | [Book-authorized journal proposal](../rust/crates/domains/accounting/src/ledger_book.rs.md) | Same account name in two Books resolves only inside its authorized chart. |
| B101-09-B | [Book-authorized journal proposal](../rust/crates/domains/accounting/src/ledger_book.rs.md) | Changed intent using the same scoped posting key conflicts. |
| B101-10-A | [Commit-time period fence](../rust/crates/domains/accounting/src/periods.rs.md) | Two contenders show close-winning writer abort without adding journal. |
| B101-10-B | [Commit-time period fence](../rust/crates/domains/accounting/src/periods.rs.md) | Approved new open-period correction preserves historical original. |
| B101-11-A | [Cash status and already-booked cash](../rust/crates/domains/accounting/src/cashbook.rs.md) | USD15 previously in clearing is applied against that clearing without extra cash debit. |
| B101-11-B | [Cash status and already-booked cash](../rust/crates/domains/accounting/src/cashbook.rs.md) | Unverified cash history leaves no new effect or payout. |
| B101-12-A | [Legacy marker repair without replay](../rust/crates/domains/accounting/src/accruals.rs.md) | Legacy USD90 reversal exists but marker missing: repair only. |
| B101-12-B | [Legacy marker repair without replay](../rust/crates/domains/accounting/src/accruals.rs.md) | Marker exists but journal absent or illegible remains unverified. |
| B101-13-A | [Exact scope and inert profile](../rust/crates/platform/offline-sync/src/sync.rs.md) | An unsupported Hustle peer sends no payload on existing journal route. |
| B101-13-B | [Exact scope and inert profile](../rust/crates/platform/offline-sync/src/sync.rs.md) | Revocation before offer keeps draft local and preserves historical source scope. |
| B101-14-A | [Versioned conflict evidence](../rust/crates/platform/offline-sync/src/conflict.rs.md) | Reverse arrival order and verify same evidence classification. |
| B101-14-B | [Versioned conflict evidence](../rust/crates/platform/offline-sync/src/conflict.rs.md) | No earlier fence and replica miss returns Unknown, not rejection. |
| B101-15-A | [Preserve legacy effect route distinction](../rust/apps/api-server/src/offline_staging.rs.md) | Disabled inert feature sends zero requests to journal paths. |
| B101-15-B | [Preserve legacy effect route distinction](../rust/apps/api-server/src/offline_staging.rs.md) | A matching authorized owner posting receipt can be adopted only under its own original posting ID. |
| B101-16-A | [Independent receipt test dimensions](../rust/apps/api-server/tests/offline_staging_http.rs.md) | Wrong Book and generation reject without receipt details. |
| B101-16-B | [Independent receipt test dimensions](../rust/apps/api-server/tests/offline_staging_http.rs.md) | Loss after owner acceptance resolves original and writes no second effect in real adapter fixture. |
| B101-17-A | [Schema compatibility fence](../rust/crates/adapters/database/src/migrations.rs.md) | Verify mode on older schema denies mutation. |
| B101-17-B | [Schema compatibility fence](../rust/crates/adapters/database/src/migrations.rs.md) | Previous build cannot become writer for newer incompatible data. |
| B101-18-A | [Backup metadata is not restore evidence](../rust/crates/domains/data/src/backup.rs.md) | Legacy metadata appears completed but missing bytes blocks. |
| B101-18-B | [Backup metadata is not restore evidence](../rust/crates/domains/data/src/backup.rs.md) | Valid archive with wrong Book fails even if bytes authenticate. |
| B101-19-A | [Static comparison gates only](../rust/xtask/src/offline_schema.rs.md) | Column added only in upgrade appears as missing from fresh create. |
| B101-19-B | [Static comparison gates only](../rust/xtask/src/offline_schema.rs.md) | Static match can coexist with interrupted local save; require independent real fixture. |
| B101-20-A | [Candidate-exact evidence](../rust/tests/financial-integrity/tests/invariants.rs.md) | One-minor difference fails before persistence on exact supported profile. |
| B101-20-B | [Candidate-exact evidence](../rust/tests/financial-integrity/tests/invariants.rs.md) | Memory and configured database results stored with distinct receipt scopes. |
