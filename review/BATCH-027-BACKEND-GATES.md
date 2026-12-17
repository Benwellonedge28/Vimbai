# Batch 027: backend qualification gates

Synthetic isolated fixtures only. Completion status for all gates: NotRun. Existing source links identify evidence surfaces, not runtime acceptance.

| Gate | Verified declaration |
|---|---|
| [DEPLOYMENT-SHARED-STORE](batch-027-backends/DEPLOYMENT-SHARED-STORE.md) | [choose--deployment_from_env](batch-027-api/database/choose--deployment_from_env.md) |
| [POSTGRES-ISOLATED-RECOVERY](batch-027-backends/POSTGRES-ISOLATED-RECOVERY.md) | [postgres_isolated_recovery--publish--L35](batch-027-api/database/postgres_isolated_recovery--publish--L35.md) |
| [POSTGRES-UNSUPPORTED-HOST](batch-027-backends/POSTGRES-UNSUPPORTED-HOST.md) | [postgres_isolated_recovery--publish--L185](batch-027-api/database/postgres_isolated_recovery--publish--L185.md) |
| [SQLITE-CLOSE-REOPEN](batch-027-backends/SQLITE-CLOSE-REOPEN.md) | [sqlite--open](batch-027-api/database/sqlite--open.md) |
| [FILE-DURABLE-SNAPSHOT](batch-027-backends/FILE-DURABLE-SNAPSHOT.md) | [file--snapshot](batch-027-api/database/file--snapshot.md) |
| [MEMORY-FIXTURE-FENCE](batch-027-backends/MEMORY-FIXTURE-FENCE.md) | [fake--snapshot](batch-027-api/database/fake--snapshot.md) |
| [SCHEMA-TRANSITION](batch-027-backends/SCHEMA-TRANSITION.md) | [migrations--decide](batch-027-api/database/migrations--decide.md) |
| [NEO4J-MIGRATION-PARITY](batch-027-backends/NEO4J-MIGRATION-PARITY.md) | [neo4j_client--connect](batch-027-api/database/neo4j_client--connect.md) |
| [SHARED-SCOPE-PARITY](batch-027-backends/SHARED-SCOPE-PARITY.md) | [shared--list](batch-027-api/database/shared--list.md) |
