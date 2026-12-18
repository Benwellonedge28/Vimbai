# Batch 102 explicitly specified readiness cases

48 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, exact backend/feature policy, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B102-01-A | [Exact source binding](../docs/trust-ci/workflows/docs/releases/candidate.md) | Expected and actual commit/tree agree and produce a bound candidate. |
| B102-01-B | [Exact source binding](../docs/trust-ci/workflows/docs/releases/candidate.md) | Same branch moves between discovery and build; hold eligibility. |
| B102-02-A | [Per-platform composite identity](../docs/trust-ci/workflows/docs/releases/provenance.md) | Retag same digest without rebuilding, exact identity retained. |
| B102-02-B | [Per-platform composite identity](../docs/trust-ci/workflows/docs/releases/provenance.md) | One platform changes while aggregate label is stable; only known members retain previous evidence for their unchanged requirement scope. |
| B102-03-A | [Verification policy binds candidate](../docs/trust-ci/workflows/docs/releases/signing.md) | Correct candidate signature and independently executed mandatory jobs can qualify. |
| B102-03-B | [Verification policy binds candidate](../docs/trust-ci/workflows/docs/releases/signing.md) | Valid signature of a different artifact fails candidate match. |
| B102-04-A | [Reader delivery versus runtime adoption](../docs/trust-ci/workflows/docs/releases/distribution.md) | Digest resolves and can be obtained in approved store, status Distributed only. |
| B102-04-B | [Reader delivery versus runtime adoption](../docs/trust-ci/workflows/docs/releases/distribution.md) | Resolved image exists but wrong platform or unsupported schema holds rollout. |
| B102-05-A | [Typed gate evidence set](../docs/trust-ci/workflows/docs/verification/evidence_contract.md) | Receipt tied to exact synthetic cents and owner cut qualifies the case. |
| B102-05-B | [Typed gate evidence set](../docs/trust-ci/workflows/docs/verification/evidence_contract.md) | Pass from a different backend stays unrelated. |
| B102-06-A | [Required case must execute](../docs/trust-ci/workflows/docs/verification/skipped_tests.md) | No database env exits zero; release gate held. |
| B102-06-B | [Required case must execute](../docs/trust-ci/workflows/docs/verification/skipped_tests.md) | All required cases run on disposable Postgres and receipts match exact candidate. |
| B102-07-A | [Disposable database identity](../docs/trust-ci/workflows/docs/workflows/financial_verification/databases.md) | Scratch Postgres starts with independent namespace and clean fixture. |
| B102-07-B | [Disposable database identity](../docs/trust-ci/workflows/docs/workflows/financial_verification/databases.md) | Adapter-only mock returns 200 but no storage completion: no Pass. |
| B102-08-A | [Actual offline restart evidence](../docs/trust-ci/workflows/docs/workflows/continuous_integration/flutter.md) | Forced stop after commit restores cents and op ID once. |
| B102-08-B | [Actual offline restart evidence](../docs/trust-ci/workflows/docs/workflows/continuous_integration/flutter.md) | Hot reload preserves memory but provides no persistence proof. |
| B102-09-A | [Required-capability closure](../docs/trust-ci/workflows/docs/verification/mandatory_gates.md) | Local plus inert checks permit exactly those flags. |
| B102-09-B | [Required-capability closure](../docs/trust-ci/workflows/docs/verification/mandatory_gates.md) | W3 owner posting receipt missing; leave W3 off. |
| B102-10-A | [Decision with blockers](../docs/trust-ci/workflows/docs/verification/readiness_assessment.md) | Artifact qualifies for staging but activation approval absent; staging-only decision. |
| B102-10-B | [Decision with blockers](../docs/trust-ci/workflows/docs/verification/readiness_assessment.md) | Provider outage blocks one required test and lists owner/next step without saying failed behavior. |
| B102-11-A | [Static versus executed checks](../docs/trust-ci/workflows/docs/workflows/maintenance/repository.md) | No static findings but job cancelled: hold. |
| B102-11-B | [Static versus executed checks](../docs/trust-ci/workflows/docs/workflows/maintenance/repository.md) | Exact successful baseline job proves only that target, not deployment. |
| B102-12-A | [Compare exact runtime candidate](../docs/trust-ci/workflows/docs/deployment/canary.md) | Ready pod with wrong digest gets held. |
| B102-12-B | [Compare exact runtime candidate](../docs/trust-ci/workflows/docs/deployment/canary.md) | Correct digest with expected scoped read and no extra effects passes its designated canary case. |
| B102-13-A | [Activation after explicit capability decision](../docs/trust-ci/workflows/docs/deployment/production.md) | Local/inert flags enabled with posting off under scoped approval. |
| B102-13-B | [Activation after explicit capability decision](../docs/trust-ci/workflows/docs/deployment/production.md) | Target scope changed after approval, request refuses before activation. |
| B102-14-A | [Staging evidence not production inheritance](../docs/trust-ci/workflows/docs/deployment/staging.md) | Staging import plus runtime exact-cents witness qualifies staging only. |
| B102-14-B | [Staging evidence not production inheritance](../docs/trust-ci/workflows/docs/deployment/staging.md) | Same image but different schema/read mode: production hold. |
| B102-15-A | [Managed Verify and separately authorized Apply](../rust/crates/adapters/database/docs/architecture/migration-model.md) | In Verify on older revision expect no DDL and explicit result. |
| B102-15-B | [Managed Verify and separately authorized Apply](../rust/crates/adapters/database/docs/architecture/migration-model.md) | Approved expansion with old-reader parity and no app-side migration. |
| B102-16-A | [Checkpoint and schema rollback](../docs/trust-ci/workflows/docs/recovery/migration_failure.md) | Chunk commits but acknowledgement lost; original witness resolved. |
| B102-16-B | [Checkpoint and schema rollback](../docs/trust-ci/workflows/docs/recovery/migration_failure.md) | Older prefix readable but new durable data incompatible with old writer; keep read-only hold. |
| B102-17-A | [Actual bytes and consistent cut](../rust/crates/adapters/database/docs/architecture/recovery-model.md) | Seal real archive bytes with correct digest and retained line counts. |
| B102-17-B | [Actual bytes and consistent cut](../rust/crates/adapters/database/docs/architecture/recovery-model.md) | Same metadata with missing body leaves backup unqualified. |
| B102-18-A | [Independent restore witness](../rust/crates/domains/data/src/backup.rs.md) | Marked-completed metadata with archive absent fails. |
| B102-18-B | [Independent restore witness](../rust/crates/domains/data/src/backup.rs.md) | Real archive contains matching records but wrong Book key denies opening. |
| B102-19-A | [Recovery target evidence](../docs/trust-ci/workflows/docs/recovery/disaster_recovery.md) | Restore spans exact cut and measured lawful timing, both evaluated independently. |
| B102-19-B | [Recovery target evidence](../docs/trust-ci/workflows/docs/recovery/disaster_recovery.md) | Post-cut committed records absent from recovery proof; RPO remains Unknown. |
| B102-20-A | [Restore routing without rewinding records](../docs/trust-ci/workflows/docs/recovery/rollback.md) | Old reader sees post-cut records correctly; revert routing without journal changes. |
| B102-20-B | [Restore routing without rewinding records](../docs/trust-ci/workflows/docs/recovery/rollback.md) | Older writer rejects expanded schema; stay fenced rather than restore prior snapshot. |
| B102-21-A | [Unknown rollout result](../docs/trust-ci/workflows/docs/recovery/interrupted_deployment.md) | Runner disconnect after actual switch; lookup confirms original digest. |
| B102-21-B | [Unknown rollout result](../docs/trust-ci/workflows/docs/recovery/interrupted_deployment.md) | Receipt not visible in lagging view; remain Unknown with no duplicate activation. |
| B102-22-A | [Evidence availability as own outcome](../docs/trust-ci/workflows/docs/troubleshooting/missing_evidence.md) | Missing Android build digest results Blocked with artifact requirement. |
| B102-22-B | [Evidence availability as own outcome](../docs/trust-ci/workflows/docs/troubleshooting/missing_evidence.md) | Database witness current candidate failed on wrong cents; report Failed, not just Missing. |
| B102-23-A | [Static shape versus runner admission](../docs/trust-ci/workflows/docs/troubleshooting/workflow_startup_failure.md) | Valid structural scan with unreachable job dependency later rejected; no runtime proof. |
| B102-23-B | [Static shape versus runner admission](../docs/trust-ci/workflows/docs/troubleshooting/workflow_startup_failure.md) | Valid workflow accepted but required job never starts; held without declaring test executed. |
| B102-24-A | [Scoped evidence visibility](../docs/trust-ci/workflows/docs/security/trust_boundaries.md) | Trusted owner sees case status and candidate digest only. |
| B102-24-B | [Scoped evidence visibility](../docs/trust-ci/workflows/docs/security/trust_boundaries.md) | Revoked principal cannot use earlier artifact reference to read scope details. |
