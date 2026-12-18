# Batch 028: backend and CI/CD evidence contracts

100 provider-specific gates and 24 CI/CD evidence contracts. All proposed, NotRun. Existing pinned tests are references, not proof a given profile has executed or passed. Nothing here authorizes live tests, deployment, money movement or publishing.

## Provider matrix

| Gate | PostgreSQL | SQLite | Explicit file | Neo4j migration read | Harness only |
|---|---|---|---|---|---|
| PROFILE-ID | [PG](batch-028-backends/PG-PROFILE-ID.md) | [SQLITE](batch-028-backends/SQLITE-PROFILE-ID.md) | [FILE](batch-028-backends/FILE-PROFILE-ID.md) | [NEO4J](batch-028-backends/NEO4J-PROFILE-ID.md) | [FIXTURE](batch-028-backends/FIXTURE-PROFILE-ID.md) |
| SCHEMA-FRONTIER | [PG](batch-028-backends/PG-SCHEMA-FRONTIER.md) | [SQLITE](batch-028-backends/SQLITE-SCHEMA-FRONTIER.md) | [FILE](batch-028-backends/FILE-SCHEMA-FRONTIER.md) | [NEO4J](batch-028-backends/NEO4J-SCHEMA-FRONTIER.md) | [FIXTURE](batch-028-backends/FIXTURE-SCHEMA-FRONTIER.md) |
| SCOPE-BINDING | [PG](batch-028-backends/PG-SCOPE-BINDING.md) | [SQLITE](batch-028-backends/SQLITE-SCOPE-BINDING.md) | [FILE](batch-028-backends/FILE-SCOPE-BINDING.md) | [NEO4J](batch-028-backends/NEO4J-SCOPE-BINDING.md) | [FIXTURE](batch-028-backends/FIXTURE-SCOPE-BINDING.md) |
| SHARED-EDGE | [PG](batch-028-backends/PG-SHARED-EDGE.md) | [SQLITE](batch-028-backends/SQLITE-SHARED-EDGE.md) | [FILE](batch-028-backends/FILE-SHARED-EDGE.md) | [NEO4J](batch-028-backends/NEO4J-SHARED-EDGE.md) | [FIXTURE](batch-028-backends/FIXTURE-SHARED-EDGE.md) |
| REPEAT-INTENT | [PG](batch-028-backends/PG-REPEAT-INTENT.md) | [SQLITE](batch-028-backends/SQLITE-REPEAT-INTENT.md) | [FILE](batch-028-backends/FILE-REPEAT-INTENT.md) | [NEO4J](batch-028-backends/NEO4J-REPEAT-INTENT.md) | [FIXTURE](batch-028-backends/FIXTURE-REPEAT-INTENT.md) |
| SINGLE-WRITER | [PG](batch-028-backends/PG-SINGLE-WRITER.md) | [SQLITE](batch-028-backends/SQLITE-SINGLE-WRITER.md) | [FILE](batch-028-backends/FILE-SINGLE-WRITER.md) | [NEO4J](batch-028-backends/NEO4J-SINGLE-WRITER.md) | [FIXTURE](batch-028-backends/FIXTURE-SINGLE-WRITER.md) |
| ATOMIC-PAIRED-STATE | [PG](batch-028-backends/PG-ATOMIC-PAIRED-STATE.md) | [SQLITE](batch-028-backends/SQLITE-ATOMIC-PAIRED-STATE.md) | [FILE](batch-028-backends/FILE-ATOMIC-PAIRED-STATE.md) | [NEO4J](batch-028-backends/NEO4J-ATOMIC-PAIRED-STATE.md) | [FIXTURE](batch-028-backends/FIXTURE-ATOMIC-PAIRED-STATE.md) |
| UNKNOWN-OUTCOME | [PG](batch-028-backends/PG-UNKNOWN-OUTCOME.md) | [SQLITE](batch-028-backends/SQLITE-UNKNOWN-OUTCOME.md) | [FILE](batch-028-backends/FILE-UNKNOWN-OUTCOME.md) | [NEO4J](batch-028-backends/NEO4J-UNKNOWN-OUTCOME.md) | [FIXTURE](batch-028-backends/FIXTURE-UNKNOWN-OUTCOME.md) |
| EXACT-MONEY | [PG](batch-028-backends/PG-EXACT-MONEY.md) | [SQLITE](batch-028-backends/SQLITE-EXACT-MONEY.md) | [FILE](batch-028-backends/FILE-EXACT-MONEY.md) | [NEO4J](batch-028-backends/NEO4J-EXACT-MONEY.md) | [FIXTURE](batch-028-backends/FIXTURE-EXACT-MONEY.md) |
| CURSOR-COVERAGE | [PG](batch-028-backends/PG-CURSOR-COVERAGE.md) | [SQLITE](batch-028-backends/SQLITE-CURSOR-COVERAGE.md) | [FILE](batch-028-backends/FILE-CURSOR-COVERAGE.md) | [NEO4J](batch-028-backends/NEO4J-CURSOR-COVERAGE.md) | [FIXTURE](batch-028-backends/FIXTURE-CURSOR-COVERAGE.md) |
| ROLLBACK-COMPAT | [PG](batch-028-backends/PG-ROLLBACK-COMPAT.md) | [SQLITE](batch-028-backends/SQLITE-ROLLBACK-COMPAT.md) | [FILE](batch-028-backends/FILE-ROLLBACK-COMPAT.md) | [NEO4J](batch-028-backends/NEO4J-ROLLBACK-COMPAT.md) | [FIXTURE](batch-028-backends/FIXTURE-ROLLBACK-COMPAT.md) |
| REOPEN-DURABILITY | [PG](batch-028-backends/PG-REOPEN-DURABILITY.md) | [SQLITE](batch-028-backends/SQLITE-REOPEN-DURABILITY.md) | [FILE](batch-028-backends/FILE-REOPEN-DURABILITY.md) | [NEO4J](batch-028-backends/NEO4J-REOPEN-DURABILITY.md) | [FIXTURE](batch-028-backends/FIXTURE-REOPEN-DURABILITY.md) |
| ARCHIVE-BYTES | [PG](batch-028-backends/PG-ARCHIVE-BYTES.md) | [SQLITE](batch-028-backends/SQLITE-ARCHIVE-BYTES.md) | [FILE](batch-028-backends/FILE-ARCHIVE-BYTES.md) | [NEO4J](batch-028-backends/NEO4J-ARCHIVE-BYTES.md) | [FIXTURE](batch-028-backends/FIXTURE-ARCHIVE-BYTES.md) |
| PRIVATE-RESTORE | [PG](batch-028-backends/PG-PRIVATE-RESTORE.md) | [SQLITE](batch-028-backends/SQLITE-PRIVATE-RESTORE.md) | [FILE](batch-028-backends/FILE-PRIVATE-RESTORE.md) | [NEO4J](batch-028-backends/NEO4J-PRIVATE-RESTORE.md) | [FIXTURE](batch-028-backends/FIXTURE-PRIVATE-RESTORE.md) |
| REPLICA-FRONTIER | [PG](batch-028-backends/PG-REPLICA-FRONTIER.md) | [SQLITE](batch-028-backends/SQLITE-REPLICA-FRONTIER.md) | [FILE](batch-028-backends/FILE-REPLICA-FRONTIER.md) | [NEO4J](batch-028-backends/NEO4J-REPLICA-FRONTIER.md) | [FIXTURE](batch-028-backends/FIXTURE-REPLICA-FRONTIER.md) |
| RETENTION-CARRY | [PG](batch-028-backends/PG-RETENTION-CARRY.md) | [SQLITE](batch-028-backends/SQLITE-RETENTION-CARRY.md) | [FILE](batch-028-backends/FILE-RETENTION-CARRY.md) | [NEO4J](batch-028-backends/NEO4J-RETENTION-CARRY.md) | [FIXTURE](batch-028-backends/FIXTURE-RETENTION-CARRY.md) |
| RESOURCE-BOUND | [PG](batch-028-backends/PG-RESOURCE-BOUND.md) | [SQLITE](batch-028-backends/SQLITE-RESOURCE-BOUND.md) | [FILE](batch-028-backends/FILE-RESOURCE-BOUND.md) | [NEO4J](batch-028-backends/NEO4J-RESOURCE-BOUND.md) | [FIXTURE](batch-028-backends/FIXTURE-RESOURCE-BOUND.md) |
| DIAGNOSTIC-REDACTION | [PG](batch-028-backends/PG-DIAGNOSTIC-REDACTION.md) | [SQLITE](batch-028-backends/SQLITE-DIAGNOSTIC-REDACTION.md) | [FILE](batch-028-backends/FILE-DIAGNOSTIC-REDACTION.md) | [NEO4J](batch-028-backends/NEO4J-DIAGNOSTIC-REDACTION.md) | [FIXTURE](batch-028-backends/FIXTURE-DIAGNOSTIC-REDACTION.md) |
| COMMIT-READBACK | [PG](batch-028-backends/PG-COMMIT-READBACK.md) | [SQLITE](batch-028-backends/SQLITE-COMMIT-READBACK.md) | [FILE](batch-028-backends/FILE-COMMIT-READBACK.md) | [NEO4J](batch-028-backends/NEO4J-COMMIT-READBACK.md) | [FIXTURE](batch-028-backends/FIXTURE-COMMIT-READBACK.md) |
| BACKEND-NO-SUBSTITUTE | [PG](batch-028-backends/PG-BACKEND-NO-SUBSTITUTE.md) | [SQLITE](batch-028-backends/SQLITE-BACKEND-NO-SUBSTITUTE.md) | [FILE](batch-028-backends/FILE-BACKEND-NO-SUBSTITUTE.md) | [NEO4J](batch-028-backends/NEO4J-BACKEND-NO-SUBSTITUTE.md) | [FIXTURE](batch-028-backends/FIXTURE-BACKEND-NO-SUBSTITUTE.md) |

## CI/CD evidence

| Contract | Required evidence |
|---|---|
| [RUN-CANDIDATE-BINDING](batch-028-ci/RUN-CANDIDATE-BINDING.md) | Run and attempt IDs, source commit, build inputs, produced artifact digests and manifest. |
| [PROFILE-IDENTITY](batch-028-ci/PROFILE-IDENTITY.md) | Provider/version, driver, deployment mode, schema revision and nonsecret configuration fingerprint. |
| [REQUIRED-GATE-REGISTER](batch-028-ci/REQUIRED-GATE-REGISTER.md) | Versioned release policy, exact gate map and current outcomes with evidence refs. |
| [PROVIDER-SKIP-ACCOUNTING](batch-028-ci/PROVIDER-SKIP-ACCOUNTING.md) | Expected provider fixtures, actual execution marker and explicit skip reason. |
| [TEST-DOUBLE-ISOLATION](batch-028-ci/TEST-DOUBLE-ISOLATION.md) | Fixture profile provenance and independent real-provider run references. |
| [FIXTURE-DATA-PROVENANCE](batch-028-ci/FIXTURE-DATA-PROVENANCE.md) | Synthetic input digest, baseline cut, fixture seed/schedule and approved scope. |
| [INDEPENDENT-ORACLE](batch-028-ci/INDEPENDENT-ORACLE.md) | Owner-side observations and collection identity distinct from subject outputs. |
| [TRANSACTION-BOUNDARY](batch-028-ci/TRANSACTION-BOUNDARY.md) | Exact interruption boundary, old/new durable states and qualified writer disposition. |
| [CONCURRENT-WRITER-OUTCOME](batch-028-ci/CONCURRENT-WRITER-OUTCOME.md) | Concurrent attempt IDs, revisions, both dispositions and actual resulting owner state. |
| [ORIGINAL-OUTCOME-RECOVERY](batch-028-ci/ORIGINAL-OUTCOME-RECOVERY.md) | Exact original operation id, independently confirmed state and resolution receipt. |
| [DURABLE-UNIQUENESS](batch-028-ci/DURABLE-UNIQUENESS.md) | Qualified identity namespace and independently observed owner records of admitted/conflicting intents. |
| [BOOTSTRAP-ISOLATION](batch-028-ci/BOOTSTRAP-ISOLATION.md) | Empty isolated scope, admitted bootstrap attempt and materialized owner identity inventory. |
| [BACKUP-CUT-PROOF](batch-028-ci/BACKUP-CUT-PROOF.md) | Scope, cut, archive manifest/object coverage and independent source attestation. |
| [RESTORE-INDEPENDENT-ANCHOR](batch-028-ci/RESTORE-INDEPENDENT-ANCHOR.md) | External checkpoint, archive digest, target, verifier, audience and verification policy. |
| [RESTORE-PRIVATE-READBACK](batch-028-ci/RESTORE-PRIVATE-READBACK.md) | Attempt, isolated destination and durable readback compared with authorized inventory. |
| [RESTORE-PUBLICATION-RECEIPT](batch-028-ci/RESTORE-PUBLICATION-RECEIPT.md) | Verifier report, current approval, exact target revision and durable target-owner receipt. |
| [RESTORE-RETENTION-COVERAGE](batch-028-ci/RESTORE-RETENTION-COVERAGE.md) | Retained archive formats and key epochs, current approved recovery dependencies and their evidence. |
| [SCHEMA-MIGRATION-PARITY](batch-028-ci/SCHEMA-MIGRATION-PARITY.md) | Ordered steps, source/destination cuts and independent record/edge checks. |
| [RELEASE-DIGEST-PROMOTION](batch-028-ci/RELEASE-DIGEST-PROMOTION.md) | Approved manifest and independent observed destination digest. |
| [PROMOTION-POLICY-FRESHNESS](batch-028-ci/PROMOTION-POLICY-FRESHNESS.md) | Policy/approval revision, dependency/environment revisions and gate expiration. |
| [ROLLBACK-ELIGIBILITY](batch-028-ci/ROLLBACK-ELIGIBILITY.md) | Prior qualified manifest, current schema/data/policy compatibility and target readback. |
| [EVIDENCE-CUSTODY](batch-028-ci/EVIDENCE-CUSTODY.md) | Immutable proof refs/digests, custody role, owner and authorized audience. |
| [RETENTION-AND-HOLDS](batch-028-ci/RETENTION-AND-HOLDS.md) | Retention policy, classifications, deadlines, approvals and qualified hold/dependency references. |
| [CHANGE-INVALIDATION](batch-028-ci/CHANGE-INVALIDATION.md) | Changed backend/schema/artifact/config/policy mapped to prior proofs and rerun obligations. |
