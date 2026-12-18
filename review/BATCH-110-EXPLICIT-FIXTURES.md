# Batch 110 explicitly specified readiness cases

48 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, archive/cut, backend, operation identity, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B110-01-A | [Verify private schema and exact readback before commit](../rust/crates/adapters/database/src/postgres/isolated_recovery.rs.md) | Existing schema gives conflict; preexisting contents stay unchanged. |
| B110-01-B | [Verify private schema and exact readback before commit](../rust/crates/adapters/database/src/postgres/isolated_recovery.rs.md) | Readback fails before transaction commit; no new schema receipt or change to active DB. |
| B110-02-A | [Prove single-artifact SQLite readiness](../rust/crates/adapters/database/src/sqlite.rs.md) | Busy checkpoint produces no published candidate. |
| B110-02-B | [Prove single-artifact SQLite readiness](../rust/crates/adapters/database/src/sqlite.rs.md) | Archived fixture reopens without sidecars and all expected exact account and journal line identities remain. |
| B110-03-A | [Distinguish qualified database durability from replica or full-service claims](../rust/crates/adapters/database/src/postgres.rs.md) | Concurrent synthetic writes in two Books preserve each expected sequence independently. |
| B110-03-B | [Distinguish qualified database durability from replica or full-service claims](../rust/crates/adapters/database/src/postgres.rs.md) | Ledger rows verified but one required non-ledger state unavailable: full-service recovery remains uncertified. |
| B110-04-A | [Check file replacement and power-loss evidence separately](../rust/crates/adapters/database/src/file.rs.md) | Interrupt before rename: previous confirmed digest remains visible; temporary bytes not qualified. |
| B110-04-B | [Check file replacement and power-loss evidence separately](../rust/crates/adapters/database/src/file.rs.md) | Successfully replaced file verified on restart independently; unfurnished power-loss case remains NotRun. |
| B110-05-A | [Resolve deployment backend explicitly after recovery](../rust/crates/adapters/database/src/choose.rs.md) | Missing configured Postgres blocks startup without alternate records. |
| B110-05-B | [Resolve deployment backend explicitly after recovery](../rust/crates/adapters/database/src/choose.rs.md) | Connected database at wrong cut/schema never qualifies even if conventional health endpoint answers. |
| B110-06-A | [Version full scope versus ledger-only archive](../rust/crates/adapters/database/src/dump.rs.md) | A ledger-only artifact verifies its three families but cannot assert identity or device recovery. |
| B110-06-B | [Version full scope versus ledger-only archive](../rust/crates/adapters/database/src/dump.rs.md) | Same totals with missing journal/account edge blocks qualified parity. |
| B110-07-A | [Keep restored historical replica evidence inactive](../rust/crates/adapters/database/src/replica_receipt.rs.md) | Restored prior receipt same amount and digest does not advance current device clock. |
| B110-07-B | [Keep restored historical replica evidence inactive](../rust/crates/adapters/database/src/replica_receipt.rs.md) | Fresh enrolled replica applying eligible signed original receipt reaches Ack exactly once. |
| B110-08-A | [Authenticate archive identity before consuming contents](../rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs.md) | Known valid authorized archive opens only under same scoped verification policy. |
| B110-08-B | [Authenticate archive identity before consuming contents](../rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs.md) | Archive bytes that differ from manifest fail qualification before staging durable rows. |
| B110-09-A | [Separate authentic source bytes from restored semantic correctness](../rust/crates/domains/security/src/data_protection/backup/restoration_requirements.rs.md) | Authentic archive whose readback omits an expected edge remains not qualified. |
| B110-09-B | [Separate authentic source bytes from restored semantic correctness](../rust/crates/domains/security/src/data_protection/backup/restoration_requirements.rs.md) | Exact manifest and trusted restored receipt permit staging but not automatic activation. |
| B110-10-A | [Keep bounded verification non-publishing](../rust/crates/domains/security/src/recovery/degraded_operation.rs.md) | Valid verify operation produces check evidence and leaves candidate destination absent. |
| B110-10-B | [Keep bounded verification non-publishing](../rust/crates/domains/security/src/recovery/degraded_operation.rs.md) | Mismatch operation/destination rejected before loading. |
| B110-11-A | [Require distinct enrolled replacement identity](../rust/crates/domains/security/src/recovery/device_requirements.rs.md) | Same device ID is not replacement proof. |
| B110-11-B | [Require distinct enrolled replacement identity](../rust/crates/domains/security/src/recovery/device_requirements.rs.md) | Distinct newly enrolled device may open eligible recovered historical custody without claiming it originated old operations. |
| B110-12-A | [Require actual archive and independently restored cut](../rust/crates/domains/data/src/backup.rs.md) | Legacy completed zero-byte metadata stays Unverified. |
| B110-12-B | [Require actual archive and independently restored cut](../rust/crates/domains/data/src/backup.rs.md) | Correct identity metadata with mismatched archive bytes never passes qualification. |
| B110-13-A | [Bind replay to owner-confirmed ordered stages](../rust/crates/domains/data/src/pipelines.rs.md) | Empty completed run does not demonstrate recovered dataset. |
| B110-13-B | [Bind replay to owner-confirmed ordered stages](../rust/crates/domains/data/src/pipelines.rs.md) | Lost ACK after owner's sink commit resolves original operation without duplicate rows. |
| B110-14-A | [Keep projection rebuild scoped and qualified](../rust/crates/domains/data/src/warehouse.rs.md) | Legacy simulated zero remains a compatibility result. |
| B110-14-B | [Keep projection rebuild scoped and qualified](../rust/crates/domains/data/src/warehouse.rs.md) | Expected 12 stable source identities require exactly 12 mapped target identities, not count-only match. |
| B110-15-A | [Compare coverage by identity and independently trusted digest](../rust/crates/kernel/ledger-services/src/integrity.rs.md) | Expected A,B and found A,C yields missing B and unexpected C. |
| B110-15-B | [Compare coverage by identity and independently trusted digest](../rust/crates/kernel/ledger-services/src/integrity.rs.md) | Matching digest from another Book never qualifies current recovery. |
| B110-16-A | [Retain workflow history without inventing posting](../rust/crates/kernel/ledger-services/src/state_machine.rs.md) | Legacy posted document without receipt remains HistoricalNotCertified. |
| B110-16-B | [Retain workflow history without inventing posting](../rust/crates/kernel/ledger-services/src/state_machine.rs.md) | Confirmed posted then archived retains both facts and original effect receipt. |
| B110-17-A | [Compare exact gap separately from legacy reconciliation](../rust/crates/kernel/ledger-services/src/control_account.rs.md) | Ledger 100.000 and subledger 100.005 retain legacy result and explicit gap magnitude 0.005. |
| B110-17-B | [Compare exact gap separately from legacy reconciliation](../rust/crates/kernel/ledger-services/src/control_account.rs.md) | Fixing discrepancy today keeps earlier source report immutable. |
| B110-18-A | [Verify exact kernel balance through recovered ledger](../rust/crates/kernel/ledger-services/src/double_entry.rs.md) | 100.001 versus 100.000 fails exact gate without fabricated offset. |
| B110-18-B | [Verify exact kernel balance through recovered ledger](../rust/crates/kernel/ledger-services/src/double_entry.rs.md) | Gap across two different native currencies remains two independent failed checks even if totals cancel arithmetically. |
| B110-19-A | [Keep original canonical account identity](../rust/crates/kernel/ledger-services/src/accounts.rs.md) | Same name in different Book cannot satisfy recovery mapping. |
| B110-19-B | [Keep original canonical account identity](../rust/crates/kernel/ledger-services/src/accounts.rs.md) | Changed title and same stable ID remains eligible if kind/purpose match. |
| B110-20-A | [Separate bounded verification from publishing authority](../rust/apps/api-server/src/bin/ledger-recovery.rs.md) | Verified qualified archive produces only verification result and leaves destination absent. |
| B110-20-B | [Separate bounded verification from publishing authority](../rust/apps/api-server/src/bin/ledger-recovery.rs.md) | Wrong checkpoint or zero approved resource budget fails before opening destination. |
| B110-21-A | [Resolve exact backend target and unknown final link](../rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs.md) | SQLite readback mismatch leaves final candidate absent. |
| B110-21-B | [Resolve exact backend target and unknown final link](../rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs.md) | After possible final link with lost acknowledgment, return Unknown until original exact target and receipt verified. |
| B110-22-A | [Keep compatibility backup state distinct from sealed evidence](../rust/apps/api-server/tests/encrypted_backup_http.rs.md) | Legacy response remains compatible without archive-qualified status. |
| B110-22-B | [Keep compatibility backup state distinct from sealed evidence](../rust/apps/api-server/tests/encrypted_backup_http.rs.md) | Synthetic Book B cannot observe backup/restore evidence for Book A. |
| B110-23-A | [Separate arithmetic API results and storage outcomes](../rust/apps/api-server/tests/ledger_http.rs.md) | Balanced validation succeeds with recovery NotRun. |
| B110-23-B | [Separate arithmetic API results and storage outcomes](../rust/apps/api-server/tests/ledger_http.rs.md) | Bad balance is rejected with original synthetic ledger unchanged. |
| B110-24-A | [Read restored report at matching explicit cut](../rust/apps/api-server/tests/general_ledger_http.rs.md) | Qualified readback preserves full scoped window and exact totals. |
| B110-24-B | [Read restored report at matching explicit cut](../rust/apps/api-server/tests/general_ledger_http.rs.md) | Missing movement with same account count fails parity and leaves candidate unqualified. |
