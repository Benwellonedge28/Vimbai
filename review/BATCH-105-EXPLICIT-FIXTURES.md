# Batch 105 explicitly specified readiness cases

46 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, method/policy revision, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B105-01-A | [Separate planning and parity from routing authority](../rust/apps/store-move/src/lib.rs.md) | Source advances from cut 100 to 101 after staging; activation cannot use proof for 100 until final covered cut is tested. |
| B105-01-B | [Separate planning and parity from routing authority](../rust/apps/store-move/src/lib.rs.md) | Another process changes target generation between planning and resume: no activation or extra target writes under stale reservation. |
| B105-02-A | [Never treat an unsuccessful exit as proof of no writes](../rust/apps/store-move/src/main.rs.md) | Move committed but optional text file write fails: verify target remains staged and same-ID recovery supplies receipt. |
| B105-02-B | [Never treat an unsuccessful exit as proof of no writes](../rust/apps/store-move/src/main.rs.md) | Rehearsal against an active destination is refused before writing, even if legacy switch is present. |
| B105-03-A | [Test cutover guard at commit rather than estimate](../rust/apps/store-move/tests/cutover.rs.md) | Perform read-only qualified plan with known endpoint IDs; compare target contents and route before and after. |
| B105-03-B | [Test cutover guard at commit rather than estimate](../rust/apps/store-move/tests/cutover.rs.md) | Target changes after plan: activation fenced; route continues to source and staged data not served. |
| B105-04-A | [Detect truncation hidden by symmetric read limits](../rust/apps/store-move/tests/move.rs.md) | Source contains three accounts and per-page budget two: qualified copy reads two pages and must include all three. |
| B105-04-B | [Detect truncation hidden by symmetric read limits](../rust/apps/store-move/tests/move.rs.md) | Target readback only exposes first two: reject parity even if first two byte digests match. |
| B105-05-A | [Version intentional restore transformations and fail on missing lineage](../rust/crates/adapters/database/src/dump.rs.md) | Truncate export on a valid line boundary: parser may read complete lines but qualification rejects missing close manifest. |
| B105-05-B | [Version intentional restore transformations and fail on missing lineage](../rust/crates/adapters/database/src/dump.rs.md) | Session preserved historically as inactive while protected workflow retains original ID and restored evidence marker; neither reactivates automatically. |
| B105-06-A | [Distinguish fresh store from unreadable schema](../rust/crates/adapters/database/src/migrations.rs.md) | Unreadable version against occupied target prevents any new step or route. |
| B105-06-B | [Distinguish fresh store from unreadable schema](../rust/crates/adapters/database/src/migrations.rs.md) | Healthy version one below candidate expected: managed Verify refuses without altering schema or advancing version. |
| B105-07-A | [Verify indexed identity as well as restored fields](../rust/crates/adapters/database/src/columns.rs.md) | Bytes match but target index says Book B instead of Book A: refuse cutover. |
| B105-07-B | [Verify indexed identity as well as restored fields](../rust/crates/adapters/database/src/columns.rs.md) | Two Books reuse the same business reference; scope-qualified reads still resolve each correct stable identity. |
| B105-08-A | [Separate static write coverage from upgrade parity](../rust/xtask/src/offline_schema.rs.md) | Fresh and upgraded installations can read the same scoped test journal and preserve exact cents, with separate receipts. |
| B105-08-B | [Separate static write coverage from upgrade parity](../rust/xtask/src/offline_schema.rs.md) | Schema check passes but upgraded journal scope is missing: runtime qualification fails and stops activation. |
| B105-09-A | [Preserve both effective lock and original transition history](../rust/crates/domains/accounting/src/periods.rs.md) | Closed then reopened remains open with both decisions identifiable. |
| B105-09-B | [Preserve both effective lock and original transition history](../rust/crates/domains/accounting/src/periods.rs.md) | Two Books closing the same month remain disjoint and neither lock can be inherited. |
| B105-10-A | [Keep opening and corrective postings distinct](../rust/crates/domains/accounting/src/opening_balances.rs.md) | Original opening USD100 and qualified reverse USD100 yield net0 with two retained effects. |
| B105-10-B | [Keep opening and corrective postings distinct](../rust/crates/domains/accounting/src/opening_balances.rs.md) | Same opening ID and changed original input digest conflicts, even if resulting balances match. |
| B105-11-A | [Reconcile stored and posted-only balances on their own bases](../rust/crates/domains/accounting/src/cashbook.rs.md) | Synthetic stored120 versus posted100 with pending20 keeps both views as distinct facts. |
| B105-11-B | [Reconcile stored and posted-only balances on their own bases](../rust/crates/domains/accounting/src/cashbook.rs.md) | Native 40 and stored rate1.25 retain base50; old unverified rate evidence stays unverified. |
| B105-12-A | [Preserve chosen match edges and remaining unmatched legs](../rust/crates/domains/accounting/src/bank_reconciliation.rs.md) | Two same-amount statement lines preserve their separate chosen links. |
| B105-12-B | [Preserve chosen match edges and remaining unmatched legs](../rust/crates/domains/accounting/src/bank_reconciliation.rs.md) | A dropped equal-and-opposite unmatched pair fails lineage verification despite identical aggregate. |
| B105-13-A | [Retain actual journal date and transfer basis](../rust/crates/domains/accounting/src/year_end_close.rs.md) | December31 snapshot remains distinct from a January1 effective close journal. |
| B105-13-B | [Retain actual journal date and transfer basis](../rust/crates/domains/accounting/src/year_end_close.rs.md) | A pre-migration close certificate and same net profit cannot hide lost retained-earnings legs. |
| B105-14-A | [Preserve authoritative membership path](../rust/crates/platform/tenancy/src/access.rs.md) | Attached Book and active eligible organization membership retains its qualifying membership route. |
| B105-14-B | [Preserve authoritative membership path](../rust/crates/platform/tenancy/src/access.rs.md) | Attached Book with inactive organization membership and active direct membership is refused on that path. |
| B105-15-A | [Preserve ownership and role distinctions](../rust/crates/platform/tenancy/src/organisation.rs.md) | Actor admin in O1 and member in O2 retains both distinct states. |
| B105-15-B | [Preserve ownership and role distinctions](../rust/crates/platform/tenancy/src/organisation.rs.md) | Duplicate display slugs survive without union; competing ownership edges block target activation. |
| B105-16-A | [Replay by original scoped offline delivery identity](../rust/crates/platform/offline-sync/src/sync.rs.md) | Same key/bytes after lost reply preserves one sequence and one delivery receipt. |
| B105-16-B | [Replay by original scoped offline delivery identity](../rust/crates/platform/offline-sync/src/sync.rs.md) | Changed bytes or revoked enrollment never creates new sequence or post. |
| B105-17-A | [Preserve stale-write policy across migration](../rust/crates/platform/offline-sync/src/conflict.rs.md) | Eligible note stale revision follows explicit configured policy and records decision. |
| B105-17-B | [Preserve stale-write policy across migration](../rust/crates/platform/offline-sync/src/conflict.rs.md) | Stale ledger family at same revision refuses; original immutable operation remains. |
| B105-18-A | [Preserve credentials without carrying active authority](../rust/crates/platform/identity/src/accounts.rs.md) | Migrated active MFA user gets a challenge, not a final session. |
| B105-18-B | [Preserve credentials without carrying active authority](../rust/crates/platform/identity/src/accounts.rs.md) | Migrated inactive account remains ineligible even after valid password. |
| B105-19-A | [Map federation by issuer and subject](../rust/crates/platform/identity/src/claims.rs.md) | Verified same issuer and subject requalify canonical principal under unchanged mapping. |
| B105-19-B | [Map federation by issuer and subject](../rust/crates/platform/identity/src/claims.rs.md) | Same email from a different provider remains distinct or unresolved. |
| B105-20-A | [Retain hosted session evidence without reviving restored sessions](../rust/crates/platform/identity/src/durable_session.rs.md) | Restored inactive session remains readable for eligible audit but cannot authorize requests. |
| B105-20-B | [Retain hosted session evidence without reviving restored sessions](../rust/crates/platform/identity/src/durable_session.rs.md) | Successful current authentication creates eligible current session independent from restored bearer. |
| B105-21-A | [Preserve session timing and end reason](../rust/crates/platform/identity/src/session.rs.md) | Previously expired session retains original deadline and reason. |
| B105-21-B | [Preserve session timing and end reason](../rust/crates/platform/identity/src/session.rs.md) | Originally unexpired reference remains archival, with no new active session from copying. |
| B105-22-A | [Prevent double redemption after cutover](../rust/crates/platform/identity/src/recovery.rs.md) | Independently verified eligible code redeems once after approved migration. |
| B105-22-B | [Prevent double redemption after cutover](../rust/crates/platform/identity/src/recovery.rs.md) | Already consumed code remains blocked; restoring older source copy cannot reenable it. |
| B105-23-A | [Bind recovery of federated auth to stable operation](../rust/crates/platform/identity/src/store.rs.md) | Reauth for approved provider persists one scoped outcome and audit record. |
| B105-23-B | [Bind recovery of federated auth to stable operation](../rust/crates/platform/identity/src/store.rs.md) | Two equal display labels across unrelated providers do not merge authorities. |
