# Where the reconciled design files went

Each part of Vimbai now has its design beside its code. These files came from `docs/reconciliation/`, `docs/design/` and `docs/trust-ci/`,
which no longer exist. Whole files were moved; "merged" means the full text was added to the end of the file named. Paths quoted inside the older evidence
are the old ones, kept because recorded hashes depend on the exact text. Use this table to follow them.

| Old path | Now |
| --- | --- |
| `rust/crates/runtime/` (every file) | `rust/crates/platform/runtime/`, same names ([ADR-019](../../../../docs/decisions/ADR-019-specialist-common-crates.md)) |
| `docs/design/DESIGN.md` | `review/design-coverage/DESIGN-AUTHORITY.md` |
| `docs/design/components/apps/flutter/lib/features/books/data/book_sync_service.dart.md` | `apps/flutter/lib/features/books/data/book_sync_service.dart.md` (merged) |
| `docs/design/components/apps/flutter/lib/features/organisations/data/organisation_service.dart.md` | `apps/flutter/lib/features/organisations/data/organisation_service.dart.md` (merged) |
| `docs/design/components/apps/flutter/test/features/books/book_sync_offline_test.dart.md` | `apps/flutter/test/features/books/book_sync_offline_test.dart.md` (merged) |
| `docs/design/components/contracts/openapi/v1/domains/book-membership.yaml.md` | `contracts/openapi/v1/domains/book-membership.yaml.md` (merged) |
| `docs/design/components/gateway/go/middleware/auth.go.md` | `gateway/go/middleware/auth.go.md` (merged) |
| `docs/design/components/gateway/go/middleware/book_context.go.md` | `gateway/go/middleware/book_context.go.md` (merged) |
| `docs/design/components/rust/Cargo.lock.md` | `rust/Cargo.lock.md` (merged) |
| `docs/design/components/rust/Cargo.toml.md` | `rust/Cargo.toml.md` (merged) |
| `docs/design/components/rust/apps/api-server/src/idempotency.rs.md` | `rust/apps/api-server/src/idempotency.rs.md` (merged) |
| `docs/design/components/rust/apps/api-server/src/identity.rs.md` | `rust/apps/api-server/src/identity.rs.md` (merged) |
| `docs/design/components/rust/apps/api-server/src/lib.rs.md` | `rust/apps/api-server/src/lib.rs.md` (merged) |
| `docs/design/components/rust/apps/api-server/src/pagination.rs.md` | `rust/apps/api-server/src/pagination.rs.md` (merged) |
| `docs/design/components/rust/apps/api-server/src/records.rs.md` | `rust/apps/api-server/src/records.rs.md` (merged) |
| `docs/design/components/rust/apps/api-server/src/tenancy_gate.rs.md` | `rust/apps/api-server/src/tenancy_gate.rs.md` (merged) |
| `docs/design/components/rust/apps/local-runtime/src/main.rs.md` | `rust/apps/local-runtime/src/main.rs.md` (merged) |
| `docs/design/components/rust/apps/store-move/src/lib.rs.md` | `rust/apps/store-move/src/lib.rs.md` (merged) |
| `docs/design/components/rust/apps/sync-server/src/main.rs.md` | `rust/apps/sync-server/src/main.rs.md` (merged) |
| `docs/design/components/rust/apps/sync-server/src/surface.rs.md` | `rust/apps/sync-server/src/surface.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/Cargo.toml.md` | `rust/crates/adapters/database/Cargo.toml.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/DESIGN.md` | `rust/crates/adapters/database/DATABASE-DESIGN.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/DESIGN.md` | `rust/crates/adapters/database/DATABASE-DESIGN.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/amounts.rs.md` | `rust/crates/adapters/database/src/amounts.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/choose.rs.md` | `rust/crates/adapters/database/src/choose.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/columns.rs.md` | `rust/crates/adapters/database/src/columns.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/dump.rs.md` | `rust/crates/adapters/database/src/dump.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/fake.rs.md` | `rust/crates/adapters/database/src/fake.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/file.rs.md` | `rust/crates/adapters/database/src/file.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/lib.rs.md` | `rust/crates/adapters/database/src/lib.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/migrations.rs.md` | `rust/crates/adapters/database/src/migrations.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/neo4j_client.rs.md` | `rust/crates/adapters/database/src/neo4j_client.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/postgres.rs.md` | `rust/crates/adapters/database/src/postgres.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/query.rs.md` | `rust/crates/adapters/database/src/query.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/read.rs.md` | `rust/crates/adapters/database/src/read.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/shared.rs.md` | `rust/crates/adapters/database/src/shared.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/sqlite.rs.md` | `rust/crates/adapters/database/src/sqlite.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/src/write.rs.md` | `rust/crates/adapters/database/src/write.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/tests/conformance/mod.rs.md` | `rust/crates/adapters/database/tests/conformance/mod.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/tests/postgres_store.rs.md` | `rust/crates/adapters/database/tests/postgres_store.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/database/tests/sqlite_store.rs.md` | `rust/crates/adapters/database/tests/sqlite_store.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/gateway/Cargo.toml.md` | `rust/crates/adapters/gateway/Cargo.toml.md` (merged) |
| `docs/design/components/rust/crates/adapters/gateway/src/addresses.rs.md` | `rust/crates/adapters/gateway/src/addresses.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/gateway/src/gateway.rs.md` | `rust/crates/adapters/gateway/src/gateway.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/wire/src/http.rs.md` | `rust/crates/adapters/wire/src/http.rs.md` (merged) |
| `docs/design/components/rust/crates/adapters/wire/src/lib.rs.md` | `rust/crates/adapters/wire/src/lib.rs.md` (merged) |
| `docs/design/components/rust/crates/common/Cargo.toml.md` | `rust/crates/common/Cargo.toml.md` (merged) |
| `docs/design/components/rust/crates/common/DESIGN.md` | `rust/crates/common/COMMON-DESIGN.md` (merged) |
| `docs/design/components/rust/crates/common/src/DESIGN.md` | `rust/crates/common/COMMON-DESIGN.md` (merged) |
| `docs/design/components/rust/crates/common/src/clock.rs.md` | `rust/crates/common/src/clock.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/currencies.rs.md` | `rust/crates/common/src/currencies.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/dates.rs.md` | `rust/crates/common/src/dates.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/document_money.rs.md` | `rust/crates/common/src/document_money.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/fx.rs.md` | `rust/crates/common/src/fx.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/hash.rs.md` | `rust/crates/common/src/hash.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/ids.rs.md` | `rust/crates/common/src/ids.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/iso_currencies.rs.md` | `rust/crates/common/src/iso_currencies.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/ledger.rs.md` | `rust/crates/common/src/ledger.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/lib.rs.md` | `rust/crates/common/src/lib.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/money.rs.md` | `rust/crates/common/src/money.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/normal.rs.md` | `rust/crates/common/src/normal.rs.md` (merged) |
| `docs/design/components/rust/crates/common/src/numbers.rs.md` | `rust/crates/common/src/numbers.rs.md` (merged) |
| `docs/design/components/rust/crates/domains/security/src/zero_trust.rs.md` | `rust/crates/domains/security/src/zero_trust.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/abac/Cargo.toml.md` | `rust/crates/platform/access-control/abac/Cargo.toml.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/abac/DESIGN.md` | `rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/abac/src/decision.rs.md` | `rust/crates/platform/access-control/abac/src/decision.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/abac/src/lib.rs.md` | `rust/crates/platform/access-control/abac/src/lib.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/abac/src/operator.rs.md` | `rust/crates/platform/access-control/abac/src/operator.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/abac/src/rule.rs.md` | `rust/crates/platform/access-control/abac/src/rule.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/abac/src/store.rs.md` | `rust/crates/platform/access-control/abac/src/store.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/abac/src/tests.rs.md` | `rust/crates/platform/access-control/abac/src/tests.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/rbac/Cargo.toml.md` | `rust/crates/platform/access-control/rbac/Cargo.toml.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/rbac/DESIGN.md` | `rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/rbac/src/assignment.rs.md` | `rust/crates/platform/access-control/rbac/src/assignment.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/rbac/src/lib.rs.md` | `rust/crates/platform/access-control/rbac/src/lib.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/rbac/src/permission.rs.md` | `rust/crates/platform/access-control/rbac/src/permission.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/rbac/src/role.rs.md` | `rust/crates/platform/access-control/rbac/src/role.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/rbac/src/store.rs.md` | `rust/crates/platform/access-control/rbac/src/store.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/access-control/rbac/src/tests.rs.md` | `rust/crates/platform/access-control/rbac/src/tests.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/Cargo.toml.md` | `rust/crates/platform/identity/Cargo.toml.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/DESIGN.md` | `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/accounts-test-reconciliation.md` | `rust/crates/platform/identity/docs/accounts-test-reconciliation.md` |
| `docs/design/components/rust/crates/platform/identity/src/accounts.rs.md` | `rust/crates/platform/identity/src/accounts.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/claims.rs.md` | `rust/crates/platform/identity/src/claims.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/clock.rs.md` | `rust/crates/platform/identity/src/clock.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/crypto.rs.md` | `rust/crates/platform/identity/src/crypto.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/discovery.rs.md` | `rust/crates/platform/identity/src/discovery.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/error.rs.md` | `rust/crates/platform/identity/src/error.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/fixtures.rs.md` | `rust/crates/platform/identity/src/fixtures.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/i18n.rs.md` | `rust/crates/platform/identity/src/i18n.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/idp.rs.md` | `rust/crates/platform/identity/src/idp.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/integration-audit.md` | `rust/crates/platform/identity/docs/integration-audit.md` |
| `docs/design/components/rust/crates/platform/identity/src/jose.rs.md` | `rust/crates/platform/identity/src/jose.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/lib.rs.md` | `rust/crates/platform/identity/src/lib.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/mfa.rs.md` | `rust/crates/platform/identity/src/mfa.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/password.rs.md` | `rust/crates/platform/identity/src/password.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/recovery.rs.md` | `rust/crates/platform/identity/src/recovery.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/saml.rs.md` | `rust/crates/platform/identity/src/saml.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/session.rs.md` | `rust/crates/platform/identity/src/session.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/store.rs.md` | `rust/crates/platform/identity/src/store.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/tests.rs.md` | `rust/crates/platform/identity/src/tests.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/identity/src/totp.rs.md` | `rust/crates/platform/identity/src/totp.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/offline-sync/src/conflict.rs.md` | `rust/crates/platform/offline-sync/src/conflict.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/offline-sync/src/lib.rs.md` | `rust/crates/platform/offline-sync/src/lib.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/offline-sync/src/sync.rs.md` | `rust/crates/platform/offline-sync/src/sync.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/tenancy/Cargo.toml.md` | `rust/crates/platform/tenancy/Cargo.toml.md` (merged) |
| `docs/design/components/rust/crates/platform/tenancy/src/access.rs.md` | `rust/crates/platform/tenancy/src/access.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/tenancy/src/lib.rs.md` | `rust/crates/platform/tenancy/src/lib.rs.md` (merged) |
| `docs/design/components/rust/crates/platform/tenancy/src/organisation.rs.md` | `rust/crates/platform/tenancy/src/organisation.rs.md` (merged) |
| `docs/design/coverage/DESIGN.md` | `review/design-coverage/DESIGN.md` |
| `docs/design/coverage/authority.md` | `review/design-coverage/authority.md` |
| `docs/design/coverage/batch-386-archive-evidence.json` | `review/design-coverage/batch-386-archive-evidence.json` |
| `docs/design/coverage/batch-386-lock-evidence.json` | `review/design-coverage/batch-386-lock-evidence.json` |
| `docs/design/coverage/batch-386-repository-graph.json` | `review/design-coverage/batch-386-repository-graph.json` |
| `docs/design/coverage/batch-386.md` | `review/design-coverage/batch-386.md` |
| `docs/design/coverage/batch-387.md` | `review/design-coverage/batch-387.md` |
| `docs/design/coverage/batch-388.md` | `review/design-coverage/batch-388.md` |
| `docs/design/coverage/batch-389.md` | `review/design-coverage/batch-389.md` |
| `docs/design/coverage/batch-390.md` | `review/design-coverage/batch-390.md` |
| `docs/design/coverage/batch-391.md` | `review/design-coverage/batch-391.md` |
| `docs/design/coverage/batch-392.md` | `review/design-coverage/batch-392.md` |
| `docs/design/coverage/batch-393.md` | `review/design-coverage/batch-393.md` |
| `docs/design/coverage/batch-394.md` | `review/design-coverage/batch-394.md` |
| `docs/design/coverage/batch-395.md` | `review/design-coverage/batch-395.md` |
| `docs/design/coverage/batch-396.md` | `review/design-coverage/batch-396.md` |
| `docs/design/coverage/batch-397.md` | `review/design-coverage/batch-397.md` |
| `docs/design/coverage/batch-398.md` | `review/design-coverage/batch-398.md` |
| `docs/design/coverage/batch-399.md` | `review/design-coverage/batch-399.md` |
| `docs/design/coverage/batch-400.md` | `review/design-coverage/batch-400.md` |
| `docs/design/coverage/batch-401.md` | `review/design-coverage/batch-401.md` |
| `docs/design/coverage/dependencies.md` | `review/design-coverage/dependencies.md` |
| `docs/design/coverage/inventory-summary.json` | `review/design-coverage/inventory-summary.json` |
| `docs/design/coverage/inventory.md` | `review/design-coverage/inventory.md` |
| `docs/design/coverage/readiness-and-freeze.md` | `review/design-coverage/readiness-and-freeze.md` |
| `docs/design/coverage/repository-path-inventory.json` | `review/design-coverage/repository-path-inventory.json` |
| `docs/design/coverage/status.json` | `review/design-coverage/status.json` |
| `docs/design/mandates/accounting-integrity.md` | `docs/architecture/mandates/accounting-integrity.md` |
| `docs/design/mandates/data-sovereignty.md` | `docs/architecture/mandates/data-sovereignty.md` |
| `docs/design/mandates/failure-isolation.md` | `docs/architecture/mandates/failure-isolation.md` |
| `docs/design/mandates/interoperability.md` | `docs/architecture/mandates/interoperability.md` |
| `docs/design/mandates/long-term-continuity.md` | `docs/architecture/mandates/long-term-continuity.md` |
| `docs/design/mandates/offline-first.md` | `docs/architecture/mandates/offline-first.md` |
| `docs/design/mandates/scalability.md` | `docs/architecture/mandates/scalability.md` |
| `docs/design/mandates/sovereign-deployment.md` | `docs/architecture/mandates/sovereign-deployment.md` |
| `docs/design/mandates/universal-applicability.md` | `docs/architecture/mandates/universal-applicability.md` |
| `docs/design/resilience/DESIGN.md` | `docs/architecture/resilience/DESIGN.md` |
| `docs/design/rust/crates/platform/identity/Cargo.toml.md` | `rust/crates/platform/identity/Cargo.toml.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/claims.rs.md` | `rust/crates/platform/identity/src/claims.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/clock.rs.md` | `rust/crates/platform/identity/src/clock.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/crypto.rs.md` | `rust/crates/platform/identity/src/crypto.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/discovery.rs.md` | `rust/crates/platform/identity/src/discovery.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/error.rs.md` | `rust/crates/platform/identity/src/error.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/i18n.rs.md` | `rust/crates/platform/identity/src/i18n.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/idp.rs.md` | `rust/crates/platform/identity/src/idp.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/jose.rs.md` | `rust/crates/platform/identity/src/jose.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/password.rs.md` | `rust/crates/platform/identity/src/password.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/saml.rs.md` | `rust/crates/platform/identity/src/saml.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/session.rs.md` | `rust/crates/platform/identity/src/session.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/store.rs.md` | `rust/crates/platform/identity/src/store.rs.md` (merged) |
| `docs/design/rust/crates/platform/identity/src/totp.rs.md` | `rust/crates/platform/identity/src/totp.rs.md` (merged) |
| `docs/design/security/DESIGN.md` | `docs/architecture/security/DESIGN.md` |
| `docs/design/security/identity/DESIGN.md` | `docs/architecture/security/identity/DESIGN.md` |
| `docs/design/security/identity/authorization-bridge.md` | `docs/architecture/security/identity/authorization-bridge.md` |
| `docs/design/security/identity/claims.md` | `docs/architecture/security/identity/claims.md` |
| `docs/design/security/threat-modelling/DESIGN.md` | `docs/architecture/security/threat-modelling/DESIGN.md` |
| `docs/design/security/threat-modelling/analysis.md` | `docs/architecture/security/threat-modelling/analysis.md` |
| `docs/design/security/threat-modelling/model.md` | `docs/architecture/security/threat-modelling/model.md` |
| `docs/design/security/threat-modelling/verification.md` | `docs/architecture/security/threat-modelling/verification.md` |
| `docs/design/security/zero-trust/DESIGN.md` | `docs/architecture/security/zero-trust/DESIGN.md` |
| `docs/design/security/zero-trust/enforcement.md` | `docs/architecture/security/zero-trust/enforcement.md` |
| `docs/design/security/zero-trust/migration.md` | `docs/architecture/security/zero-trust/migration.md` |
| `docs/design/sync/membership-snapshot.md` | `docs/architecture/sync/membership-snapshot.md` |
| `docs/design/sync/migration-v2-ddl.md` | `docs/architecture/sync/migration-v2-ddl.md` |
| `docs/design/sync/migration-v2-vectors.json` | `docs/architecture/sync/migration-v2-vectors.json` |
| `docs/design/sync/migration-v2.md` | `docs/architecture/sync/migration-v2.md` |
| `docs/design/sync/protocol-v2-vectors.json` | `docs/architecture/sync/protocol-v2-vectors.json` |
| `docs/design/sync/protocol-v2.md` | `docs/architecture/sync/protocol-v2.md` |
| `docs/design/sync/replay-and-cursor-ddl.md` | `docs/architecture/sync/replay-and-cursor-ddl.md` |
| `docs/design/sync/replay-and-cursor-state.md` | `docs/architecture/sync/replay-and-cursor-state.md` |
| `docs/design/sync/replay-and-cursor-vectors.json` | `docs/architecture/sync/replay-and-cursor-vectors.json` |
| `docs/design/sync/store-contract.md` | `docs/architecture/sync/store-contract.md` |
| `docs/reconciliation/BASELINE-FEATURE-PRESERVATION-AUDIT.md` | `review/reconciliation/BASELINE-FEATURE-PRESERVATION-AUDIT.md` |
| `docs/reconciliation/MASTER-ARCHITECTURAL-RECONCILIATION.md` | `docs/architecture/MASTER-ARCHITECTURAL-RECONCILIATION.md` |
| `docs/reconciliation/SHA256SUMS` | `review/reconciliation/SHA256SUMS` |
| `docs/reconciliation/accounting/rust/crates/domains/accounting/assurance/INDEPENDENT-RECONCILIATION-BOUNDARY.md` | `rust/crates/domains/accounting/docs/assurance/INDEPENDENT-RECONCILIATION-BOUNDARY.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/COMMON-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/COMMON-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/calendar/CALENDAR-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/calendar/CALENDAR-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/classification/CLASSIFICATION-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/classification/CLASSIFICATION-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/commodities/COMMODITIES-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/commodities/COMMODITIES-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/contracts/CONTRACTS-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/contracts/CONTRACTS-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/currency/CURRENCY-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/currency/CURRENCY-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md` | `review/reconciliation/baseline-evidence/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/market_data/MARKET-DATA-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/market_data/MARKET-DATA-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/standards/STANDARDS-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/standards/STANDARDS-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/statistics/STATISTICS-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/statistics/STATISTICS-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/units/UNITS-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/units/UNITS-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/common/valuation/VALUATION-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/common/valuation/VALUATION-DESIGN.md` |
| `docs/reconciliation/baseline-evidence/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md` | `review/reconciliation/baseline-evidence/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md` |
| `docs/reconciliation/common/rust/crates/common/COMMON-DESIGN.md` | `rust/crates/common/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md` | `rust/crates/common/actuarial/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/actuarial/RECONCILIATION-WORKING.md` | `rust/crates/common/actuarial/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-AUTHORITATIVE-COMMON-CONTRACT-BINDING.md` | `rust/crates/common/docs/assurance/ACCOUNTING-AUTHORITATIVE-COMMON-CONTRACT-BINDING.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COLLECTIVE-CONSUMER-RECONCILIATION.md` | `rust/crates/common/docs/assurance/ACCOUNTING-COLLECTIVE-CONSUMER-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md` | `rust/crates/common/docs/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md` | `rust/crates/common/docs/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md` | `rust/crates/common/docs/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md` | `rust/crates/common/docs/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md` | `rust/crates/common/docs/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-06.md` | `rust/crates/common/docs/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-06.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACCOUNTING-CONSUMER-CORRECTIVE-SPECIFICATIONS.md` | `rust/crates/common/docs/assurance/ACCOUNTING-CONSUMER-CORRECTIVE-SPECIFICATIONS.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ACTUARIAL-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/actuarial/docs/assurance/ACTUARIAL-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ADR-RECONCILIATION.md` | `rust/crates/common/docs/assurance/ADR-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ARCHITECTURAL-CLOSURE-GAP-REASSESSMENT.md` | `rust/crates/common/docs/assurance/ARCHITECTURAL-CLOSURE-GAP-REASSESSMENT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/BASELINE-CONTINUITY.md` | `rust/crates/common/docs/assurance/BASELINE-CONTINUITY.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/BUILD-RELEASE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/BUILD-RELEASE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/calendar/docs/assurance/CALENDAR-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-01.md` | `rust/crates/common/calendar/docs/assurance/CALENDAR-ORIGINAL-RECOVERY-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-02.md` | `rust/crates/common/calendar/docs/assurance/CALENDAR-ORIGINAL-RECOVERY-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-03.md` | `rust/crates/common/calendar/docs/assurance/CALENDAR-ORIGINAL-RECOVERY-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-04.md` | `rust/crates/common/calendar/docs/assurance/CALENDAR-ORIGINAL-RECOVERY-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-05.md` | `rust/crates/common/calendar/docs/assurance/CALENDAR-ORIGINAL-RECOVERY-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-06.md` | `rust/crates/common/calendar/docs/assurance/CALENDAR-ORIGINAL-RECOVERY-06.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-07.md` | `rust/crates/common/calendar/docs/assurance/CALENDAR-ORIGINAL-RECOVERY-07.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CANDIDATE-DEPENDENCY-ADMISSION-REVIEW.md` | `rust/crates/common/docs/assurance/CANDIDATE-DEPENDENCY-ADMISSION-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CANONICAL-DEPENDENCY-GRAPH-REASSESSMENT.md` | `rust/crates/common/docs/assurance/CANONICAL-DEPENDENCY-GRAPH-REASSESSMENT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CANONICAL-IDENTITY-EVIDENCE-CLOSURE.md` | `rust/crates/common/docs/assurance/CANONICAL-IDENTITY-EVIDENCE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CANONICAL-INTERFACE-BINDING.md` | `rust/crates/common/docs/assurance/CANONICAL-INTERFACE-BINDING.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CANONICAL-PACKAGE-ALLOCATION.md` | `rust/crates/common/docs/assurance/CANONICAL-PACKAGE-ALLOCATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CANONICAL-TYPE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/CANONICAL-TYPE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CLASSIFICATION-CROSSWALK-INTERFACE-CLOSURE.md` | `rust/crates/common/classification/docs/assurance/CLASSIFICATION-CROSSWALK-INTERFACE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CLASSIFICATION-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/classification/docs/assurance/CLASSIFICATION-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/classification/docs/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md` | `rust/crates/common/classification/docs/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-ARCHITECTURAL-CLOSURE-ASSESSMENT.md` | `rust/crates/common/docs/assurance/COLLECTIVE-ARCHITECTURAL-CLOSURE-ASSESSMENT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-AUTHORITATIVE-TYPE-BINDING.md` | `rust/crates/common/docs/assurance/COLLECTIVE-AUTHORITATIVE-TYPE-BINDING.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-COMMON-VERIFICATION.md` | `rust/crates/common/docs/assurance/COLLECTIVE-COMMON-VERIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md` | `rust/crates/common/docs/assurance/COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-CONSUMER-IDENTITY-SOURCE-INVENTORY.md` | `rust/crates/common/docs/assurance/COLLECTIVE-CONSUMER-IDENTITY-SOURCE-INVENTORY.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-CONSUMER-MIGRATION-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COLLECTIVE-CONSUMER-MIGRATION-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-CONSUMER-MIGRATION-REVIEW.md` | `rust/crates/common/docs/assurance/COLLECTIVE-CONSUMER-MIGRATION-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-IMPLEMENTATION-HANDOVER.md` | `rust/crates/common/docs/assurance/COLLECTIVE-IMPLEMENTATION-HANDOVER.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-IMPLEMENTATION-SEQUENCING.md` | `rust/crates/common/docs/assurance/COLLECTIVE-IMPLEMENTATION-SEQUENCING.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-INTERFACE-DEPENDENCY-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COLLECTIVE-INTERFACE-DEPENDENCY-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-PREREQUISITE-CLOSURE-REASSESSMENT.md` | `rust/crates/common/docs/assurance/COLLECTIVE-PREREQUISITE-CLOSURE-REASSESSMENT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COLLECTIVE-READINESS-REASSESSMENT.md` | `rust/crates/common/docs/assurance/COLLECTIVE-READINESS-REASSESSMENT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMODITIES-CONTEXTUAL-MEASUREMENT-CLOSURE.md` | `rust/crates/common/commodities/docs/assurance/COMMODITIES-CONTEXTUAL-MEASUREMENT-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMODITIES-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/commodities/docs/assurance/COMMODITIES-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ARCHITECTURAL-READINESS-DECISION.md` | `rust/crates/common/docs/assurance/COMMON-ARCHITECTURAL-READINESS-DECISION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-COLLECTIVE-FOUNDATIONAL-IMPLEMENTATION-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COMMON-COLLECTIVE-FOUNDATIONAL-IMPLEMENTATION-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-COLLECTIVE-PROVIDER-CONSOLIDATION.md` | `rust/crates/common/docs/assurance/COMMON-COLLECTIVE-PROVIDER-CONSOLIDATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-COLLECTIVE-SPECIALIST-IMPLEMENTATION-ENTRY.md` | `rust/crates/common/docs/assurance/COMMON-COLLECTIVE-SPECIALIST-IMPLEMENTATION-ENTRY.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-01.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-02.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-03.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-04.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-05.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-06.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-06.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-07.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-07.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-08.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-08.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-09.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-09.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-10.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-10.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-11.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-11.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-12.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-12.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-13.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-13.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-14.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-14.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-INDEPENDENCE-CONTRACT.md` | `rust/crates/common/docs/assurance/COMMON-CONSUMER-INDEPENDENCE-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-D4-READINESS-REASSESSMENT.md` | `rust/crates/common/docs/assurance/COMMON-D4-READINESS-REASSESSMENT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-DESIGN-FREEZE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COMMON-DESIGN-FREEZE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-IDENTITY-HASH-FX-LEGACY-PROJECTION-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COMMON-IDENTITY-HASH-FX-LEGACY-PROJECTION-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-NUMERICAL-IMPLEMENTATION-PREREQUISITE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COMMON-NUMERICAL-IMPLEMENTATION-PREREQUISITE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ONLY-IMPLEMENTATION-ENTRY-CHECKPOINT.md` | `rust/crates/common/docs/assurance/COMMON-ONLY-IMPLEMENTATION-ENTRY-CHECKPOINT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-DESIGN-RECOVERY-INDEX.md` | `rust/crates/common/docs/assurance/COMMON-ORIGINAL-DESIGN-RECOVERY-INDEX.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-01.md` | `rust/crates/common/docs/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-02.md` | `rust/crates/common/docs/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-03.md` | `rust/crates/common/docs/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-04.md` | `rust/crates/common/docs/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-05.md` | `rust/crates/common/docs/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-06.md` | `rust/crates/common/docs/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-06.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-07.md` | `rust/crates/common/docs/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-07.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-01.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-02.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-03.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-04.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PREREQUISITE-ROUTING-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-PREREQUISITE-ROUTING-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-DISCOVERY-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-PROVIDER-DISCOVERY-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-INTERFACE-EVIDENCE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-PROVIDER-INTERFACE-EVIDENCE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-01.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-02.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-03.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-04.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-05.md` | `rust/crates/common/docs/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMMON-TEMPORAL-CURRENCY-REFERENCE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/COMMON-TEMPORAL-CURRENCY-REFERENCE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-SIGNATURE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/COMPATIBILITY-ASSEMBLY-SIGNATURE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMPLETE-REPOSITORY-TREE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/COMPLETE-REPOSITORY-TREE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/COMPOSITE-PREREQUISITE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/COMPOSITE-PREREQUISITE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` | `rust/crates/common/docs/assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md` | `rust/crates/common/docs/assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CONSOLIDATED-DIRECTORY-ARCHITECTURE.md` | `rust/crates/common/docs/assurance/CONSOLIDATED-DIRECTORY-ARCHITECTURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CONSUMER-COMPATIBILITY-CUTOVER-QUALIFICATION.md` | `rust/crates/common/docs/assurance/CONSUMER-COMPATIBILITY-CUTOVER-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CONSUMER-DEPENDENCY-EVIDENCE.md` | `rust/crates/common/docs/assurance/CONSUMER-DEPENDENCY-EVIDENCE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CONSUMER-MIGRATION.md` | `rust/crates/common/docs/assurance/CONSUMER-MIGRATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CONTRACTS-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/contracts/docs/assurance/CONTRACTS-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CROSS-SPECIALIST-OWNERSHIP-AUDIT.md` | `rust/crates/common/docs/assurance/CROSS-SPECIALIST-OWNERSHIP-AUDIT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md` | `rust/crates/common/currency/docs/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/currency/docs/assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-01.md` | `rust/crates/common/currency/docs/assurance/CURRENCY-ORIGINAL-RECOVERY-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-02.md` | `rust/crates/common/currency/docs/assurance/CURRENCY-ORIGINAL-RECOVERY-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-03.md` | `rust/crates/common/currency/docs/assurance/CURRENCY-ORIGINAL-RECOVERY-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-04.md` | `rust/crates/common/currency/docs/assurance/CURRENCY-ORIGINAL-RECOVERY-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-05.md` | `rust/crates/common/currency/docs/assurance/CURRENCY-ORIGINAL-RECOVERY-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/DEPENDENCY-GOVERNANCE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/DEPENDENCY-GOVERNANCE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/DEPENDENCY-GRAPH-QUALIFICATION.md` | `rust/crates/common/docs/assurance/DEPENDENCY-GRAPH-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/ECONOMIC-EVENTS-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/economic_events/docs/assurance/ECONOMIC-EVENTS-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/EXACT-ALLOCATION-CORRECTION.md` | `rust/crates/common/docs/assurance/EXACT-ALLOCATION-CORRECTION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/EXACT-MONEY-CORRECTNESS-QUALIFICATION.md` | `rust/crates/common/docs/assurance/EXACT-MONEY-CORRECTNESS-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/EXPLICIT-OWNERSHIP-DECISIONS.md` | `rust/crates/common/docs/assurance/EXPLICIT-OWNERSHIP-DECISIONS.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FAILURE-RESILIENCE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/FAILURE-RESILIENCE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FILE-DEPENDENCY-RECONCILIATION.md` | `rust/crates/common/docs/assurance/FILE-DEPENDENCY-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FILE-LEVEL-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/FILE-LEVEL-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FILE-WAVE-TRACEABILITY.md` | `rust/crates/common/docs/assurance/FILE-WAVE-TRACEABILITY.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FINANCIAL-INSTRUMENTS-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/financial_instruments/docs/assurance/FINANCIAL-INSTRUMENTS-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md` | `rust/crates/common/docs/assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FINANCIAL-MATHEMATICS-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/financial_math/docs/assurance/FINANCIAL-MATHEMATICS-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md` | `rust/crates/common/docs/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FOUNDATIONAL-INTEGRITY-QUALIFICATION.md` | `rust/crates/common/docs/assurance/FOUNDATIONAL-INTEGRITY-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/FOUNDATIONAL-SIGNATURE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/FOUNDATIONAL-SIGNATURE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/G1-NUMERICAL-PACKAGE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/G1-NUMERICAL-PACKAGE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md` | `rust/crates/common/docs/assurance/G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` | `rust/crates/common/docs/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md` | `rust/crates/common/docs/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md` | `rust/crates/common/docs/assurance/G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/GENERIC-NUMERICAL-OWNERSHIP-QUALIFICATION.md` | `rust/crates/common/docs/assurance/GENERIC-NUMERICAL-OWNERSHIP-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/IMPLEMENTATION-SEQUENCING-QUALIFICATION.md` | `rust/crates/common/docs/assurance/IMPLEMENTATION-SEQUENCING-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-ACTUARIAL-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-ACTUARIAL-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-COMPATIBILITY-ENCODING-CRYPTOGRAPHY-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-COMPATIBILITY-ENCODING-CRYPTOGRAPHY-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-01.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-02.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-03.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-04.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-05.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-06.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-06.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-07.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-07.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-LEGACY-FOUNDATIONAL-VALIDATION-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-LEGACY-FOUNDATIONAL-VALIDATION-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-MARKET-DATA-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-MARKET-DATA-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-NUMERICAL-ASSURANCE-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-NUMERICAL-ASSURANCE-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-PORTABLE-CONFORMANCE-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-PORTABLE-CONFORMANCE-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-PREREQUISITE-EVIDENCE-AUDIT.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-PREREQUISITE-EVIDENCE-AUDIT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-QUANTITATIVE-SPECIALIST-CONFORMANCE-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-QUANTITATIVE-SPECIALIST-CONFORMANCE-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-SPECIALIST-REFERENCE-CONFORMANCE-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-SPECIALIST-REFERENCE-CONFORMANCE-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-SPECIALIST-SEMANTIC-CONFORMANCE-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-SPECIALIST-SEMANTIC-CONFORMANCE-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-STATISTICAL-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-VALUATION-PREREQUISITES.md` | `rust/crates/common/docs/assurance/INDIVIDUAL-VALUATION-PREREQUISITES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-SIGNATURE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/INSTRUMENT-CONTRACT-EVENT-SIGNATURE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md` | `rust/crates/common/docs/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INTERNATIONALISATION-INTERFACE-CLOSURE.md` | `rust/crates/common/internationalisation/docs/assurance/INTERNATIONALISATION-INTERFACE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INTERNATIONALISATION-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/internationalisation/docs/assurance/INTERNATIONALISATION-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/INTEROPERABILITY-QUALIFICATION.md` | `rust/crates/common/docs/assurance/INTEROPERABILITY-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-AUTHORITY-INTERFACE-CLOSURE.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-AUTHORITY-INTERFACE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-01.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-ORIGINAL-RECOVERY-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-02.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-ORIGINAL-RECOVERY-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-03.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-ORIGINAL-RECOVERY-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-04.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-ORIGINAL-RECOVERY-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-05.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-ORIGINAL-RECOVERY-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-06.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-ORIGINAL-RECOVERY-06.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-07.md` | `rust/crates/common/jurisdiction/docs/assurance/JURISDICTION-ORIGINAL-RECOVERY-07.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/LEDGER-BOUNDARY-RECONCILIATION.md` | `rust/crates/common/docs/assurance/LEDGER-BOUNDARY-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/LEDGER-CORE-COMMON-SOURCE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/LEDGER-CORE-COMMON-SOURCE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/LEDGER-SERVICES-COMMON-SOURCE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/LEDGER-SERVICES-COMMON-SOURCE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/LOSSLESS-WIRE-REPRESENTATION-QUALIFICATION.md` | `rust/crates/common/docs/assurance/LOSSLESS-WIRE-REPRESENTATION-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/market_data/docs/assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md` | `rust/crates/common/docs/assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` | `rust/crates/common/docs/assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MODULE-VISIBILITY-EXPORT-QUALIFICATION.md` | `rust/crates/common/docs/assurance/MODULE-VISIBILITY-EXPORT-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MONETARY-ARITHMETIC-ALLOCATION-CLOSURE.md` | `rust/crates/common/docs/assurance/MONETARY-ARITHMETIC-ALLOCATION-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MONETARY-CONSUMER-QUALIFICATION.md` | `rust/crates/common/docs/assurance/MONETARY-CONSUMER-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md` | `rust/crates/common/docs/assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/MONEY-SOURCE-CORRECTIVE-CONTRACTS.md` | `rust/crates/common/docs/assurance/MONEY-SOURCE-CORRECTIVE-CONTRACTS.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md` | `rust/crates/common/docs/assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md` | `rust/crates/common/docs/assurance/NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/NUMERICAL-EXTENSION-CONTRACT-QUALIFICATION.md` | `rust/crates/common/docs/assurance/NUMERICAL-EXTENSION-CONTRACT-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/NUMERICAL-MONETARY-SIGNATURE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/NUMERICAL-MONETARY-SIGNATURE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/NUMERICAL-PREREQUISITE-CLOSURE.md` | `rust/crates/common/docs/assurance/NUMERICAL-PREREQUISITE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md` | `rust/crates/common/docs/assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/OBSERVABILITY-DIAGNOSTICS-QUALIFICATION.md` | `rust/crates/common/docs/assurance/OBSERVABILITY-DIAGNOSTICS-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md` | `rust/crates/common/docs/assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/PUBLIC-INTERFACE-CONTRACT.md` | `rust/crates/common/docs/assurance/PUBLIC-INTERFACE-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/REMAINING-PREREQUISITE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/REMAINING-PREREQUISITE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/REPOSITORY-BASELINE-IMPLEMENTATION-ENTRY.md` | `rust/crates/common/docs/assurance/REPOSITORY-BASELINE-IMPLEMENTATION-ENTRY.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/REQUIREMENT-TRACEABILITY.md` | `rust/crates/common/docs/assurance/REQUIREMENT-TRACEABILITY.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/RUST-PUBLIC-INTERFACE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/RUST-PUBLIC-INTERFACE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SCALABILITY-PERFORMANCE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/SCALABILITY-PERFORMANCE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SECURITY-TRUST-QUALIFICATION.md` | `rust/crates/common/docs/assurance/SECURITY-TRUST-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SEMANTIC-PREREQUISITE-OWNERSHIP.md` | `rust/crates/common/docs/assurance/SEMANTIC-PREREQUISITE-OWNERSHIP.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SHARED-ERROR-PROPAGATION-QUALIFICATION.md` | `rust/crates/common/docs/assurance/SHARED-ERROR-PROPAGATION-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md` | `rust/crates/common/docs/assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md` | `rust/crates/common/docs/assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SOURCE-RECONCILIATION.md` | `rust/crates/common/docs/assurance/SOURCE-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SPECIALIST-ORIGINAL-RECONCILIATION.md` | `rust/crates/common/docs/assurance/SPECIALIST-ORIGINAL-RECONCILIATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/STANDARDS-ADOPTION-INTERFACE-CLOSURE.md` | `rust/crates/common/standards/docs/assurance/STANDARDS-ADOPTION-INTERFACE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/STANDARDS-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/standards/docs/assurance/STANDARDS-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md` | `rust/crates/common/docs/assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/STATISTICS-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/statistics/docs/assurance/STATISTICS-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | `rust/crates/common/docs/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-QUALIFICATION.md` | `rust/crates/common/docs/assurance/SUPPORTING-ARTIFACT-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/SUPPORTING-INTERFACE-QUALIFICATION.md` | `rust/crates/common/docs/assurance/SUPPORTING-INTERFACE-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/TEMPORAL-HISTORICAL-QUALIFICATION.md` | `rust/crates/common/docs/assurance/TEMPORAL-HISTORICAL-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md` | `rust/crates/common/docs/assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/TESTING-VERIFICATION-QUALIFICATION.md` | `rust/crates/common/docs/assurance/TESTING-VERIFICATION-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md` | `rust/crates/common/docs/assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/units/docs/assurance/UNITS-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-01.md` | `rust/crates/common/units/docs/assurance/UNITS-ORIGINAL-RECOVERY-01.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-02.md` | `rust/crates/common/units/docs/assurance/UNITS-ORIGINAL-RECOVERY-02.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-03.md` | `rust/crates/common/units/docs/assurance/UNITS-ORIGINAL-RECOVERY-03.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-04.md` | `rust/crates/common/units/docs/assurance/UNITS-ORIGINAL-RECOVERY-04.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-05.md` | `rust/crates/common/units/docs/assurance/UNITS-ORIGINAL-RECOVERY-05.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-06.md` | `rust/crates/common/units/docs/assurance/UNITS-ORIGINAL-RECOVERY-06.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-07.md` | `rust/crates/common/units/docs/assurance/UNITS-ORIGINAL-RECOVERY-07.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/VALUATION-ORIGINAL-CLOSURE-REVIEW.md` | `rust/crates/common/valuation/docs/assurance/VALUATION-ORIGINAL-CLOSURE-REVIEW.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/WORKSPACE-DEPENDENCY-QUALIFICATION.md` | `rust/crates/common/docs/assurance/WORKSPACE-DEPENDENCY-QUALIFICATION.md` |
| `docs/reconciliation/common/rust/crates/common/assurance/WORKSPACE-LOCKFILE-CONSUMER-BASELINE.md` | `rust/crates/common/docs/assurance/WORKSPACE-LOCKFILE-CONSUMER-BASELINE.md` |
| `docs/reconciliation/common/rust/crates/common/calendar/CALENDAR-DESIGN.md` | `rust/crates/common/calendar/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/calendar/RECONCILIATION-WORKING.md` | `rust/crates/common/calendar/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/classification/CLASSIFICATION-DESIGN.md` | `rust/crates/common/classification/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/classification/RECONCILIATION-WORKING.md` | `rust/crates/common/classification/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/commodities/COMMODITIES-DESIGN.md` | `rust/crates/common/commodities/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/commodities/RECONCILIATION-WORKING.md` | `rust/crates/common/commodities/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md` | `rust/crates/common/docs/conformance/PORTABLE-CONFORMANCE.md` |
| `docs/reconciliation/common/rust/crates/common/contracts/CONTRACTS-DESIGN.md` | `rust/crates/common/contracts/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/contracts/RECONCILIATION-WORKING.md` | `rust/crates/common/contracts/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/currency/CURRENCY-DESIGN.md` | `rust/crates/common/currency/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/currency/RECONCILIATION-WORKING.md` | `rust/crates/common/currency/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md` | `rust/crates/common/economic_events/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/economic_events/RECONCILIATION-WORKING.md` | `rust/crates/common/economic_events/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md` | `rust/crates/common/financial_instruments/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/financial_instruments/RECONCILIATION-WORKING.md` | `rust/crates/common/financial_instruments/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md` | `rust/crates/common/financial_math/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/financial_math/RECONCILIATION-WORKING.md` | `rust/crates/common/financial_math/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md` | `rust/crates/common/internationalisation/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/internationalisation/RECONCILIATION-WORKING.md` | `rust/crates/common/internationalisation/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md` | `rust/crates/common/jurisdiction/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/jurisdiction/RECONCILIATION-WORKING.md` | `rust/crates/common/jurisdiction/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/market_data/MARKET-DATA-DESIGN.md` | `rust/crates/common/market_data/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/market_data/RECONCILIATION-WORKING.md` | `rust/crates/common/market_data/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/CANONICAL-ENCODING.md` | `rust/crates/common/docs/specifications/CANONICAL-ENCODING.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/EXACT-NUMERIC-SEMANTICS.md` | `rust/crates/common/docs/specifications/EXACT-NUMERIC-SEMANTICS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/MONETARY-SEMANTICS.md` | `rust/crates/common/docs/specifications/MONETARY-SEMANTICS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md` | `rust/crates/common/docs/specifications/RESOURCE-AND-FAILURE-MODEL.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/actuarial/CONTINGENT-PROJECTION-CONTRACT.md` | `rust/crates/common/actuarial/docs/specifications/CONTINGENT-PROJECTION-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | `rust/crates/common/actuarial/docs/specifications/LIFE-CONTINGENT-MODELS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/calendar/TEMPORAL-CONVENTIONS.md` | `rust/crates/common/calendar/docs/specifications/TEMPORAL-CONVENTIONS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/calendar/TEMPORAL-REPLAY-CONTRACT.md` | `rust/crates/common/calendar/docs/specifications/TEMPORAL-REPLAY-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/classification/CLASSIFICATION-CROSSWALK-CONTRACT.md` | `rust/crates/common/classification/docs/specifications/CLASSIFICATION-CROSSWALK-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/classification/SCHEME-SEMANTICS.md` | `rust/crates/common/classification/docs/specifications/SCHEME-SEMANTICS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/commodities/REFERENCE-SEMANTICS.md` | `rust/crates/common/commodities/docs/specifications/REFERENCE-SEMANTICS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/contracts/OBLIGATION-LIFECYCLE-CONTRACT.md` | `rust/crates/common/contracts/docs/specifications/OBLIGATION-LIFECYCLE-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/contracts/TERM-SEMANTICS.md` | `rust/crates/common/contracts/docs/specifications/TERM-SEMANTICS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/currency/DENOMINATION-HISTORY-CONTRACT.md` | `rust/crates/common/currency/docs/specifications/DENOMINATION-HISTORY-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/currency/IDENTITY-AND-DENOMINATION.md` | `rust/crates/common/currency/docs/specifications/IDENTITY-AND-DENOMINATION.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/economic_events/OCCURRENCE-EVIDENCE-CONTRACT.md` | `rust/crates/common/economic_events/docs/specifications/OCCURRENCE-EVIDENCE-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/economic_events/OCCURRENCE-SEMANTICS.md` | `rust/crates/common/economic_events/docs/specifications/OCCURRENCE-SEMANTICS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/financial_instruments/INSTRUMENT-TERMS-AND-SETTLEMENT-CONTRACT.md` | `rust/crates/common/financial_instruments/docs/specifications/INSTRUMENT-TERMS-AND-SETTLEMENT-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/financial_instruments/PAYOFF-SEMANTICS.md` | `rust/crates/common/financial_instruments/docs/specifications/PAYOFF-SEMANTICS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/financial_math/FINANCIAL-MODELS.md` | `rust/crates/common/financial_math/docs/specifications/FINANCIAL-MODELS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/financial_math/SOLVER-AND-CURVE-CONTRACT.md` | `rust/crates/common/financial_math/docs/specifications/SOLVER-AND-CURVE-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/internationalisation/PRESENTATION-ISOLATION-CONTRACT.md` | `rust/crates/common/internationalisation/docs/specifications/PRESENTATION-ISOLATION-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/internationalisation/PRESENTATION.md` | `rust/crates/common/internationalisation/docs/specifications/PRESENTATION.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | `rust/crates/common/jurisdiction/docs/specifications/AUTHORITY-AND-VALIDITY.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/jurisdiction/AUTHORITY-CLAIM-CONTRACT.md` | `rust/crates/common/jurisdiction/docs/specifications/AUTHORITY-CLAIM-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/market_data/MARKET-OBSERVATION-SELECTION-CONTRACT.md` | `rust/crates/common/market_data/docs/specifications/MARKET-OBSERVATION-SELECTION-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/market_data/OBSERVATION-PROVENANCE.md` | `rust/crates/common/market_data/docs/specifications/OBSERVATION-PROVENANCE.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/standards/EDITION-AND-ADOPTION.md` | `rust/crates/common/standards/docs/specifications/EDITION-AND-ADOPTION.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/standards/STANDARDS-ADOPTION-CONTRACT.md` | `rust/crates/common/standards/docs/specifications/STANDARDS-ADOPTION-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/statistics/ESTIMATION-AND-REPLAY-CONTRACT.md` | `rust/crates/common/statistics/docs/specifications/ESTIMATION-AND-REPLAY-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/statistics/STATISTICAL-MODELS.md` | `rust/crates/common/statistics/docs/specifications/STATISTICAL-MODELS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/units/CONVERSION-EVIDENCE-CONTRACT.md` | `rust/crates/common/units/docs/specifications/CONVERSION-EVIDENCE-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/units/DIMENSIONAL-ALGEBRA.md` | `rust/crates/common/units/docs/specifications/DIMENSIONAL-ALGEBRA.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/valuation/MEASUREMENT-MODELS.md` | `rust/crates/common/valuation/docs/specifications/MEASUREMENT-MODELS.md` |
| `docs/reconciliation/common/rust/crates/common/specifications/valuation/MEASUREMENT-REPRODUCIBILITY-CONTRACT.md` | `rust/crates/common/valuation/docs/specifications/MEASUREMENT-REPRODUCIBILITY-CONTRACT.md` |
| `docs/reconciliation/common/rust/crates/common/standards/RECONCILIATION-WORKING.md` | `rust/crates/common/standards/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/standards/STANDARDS-DESIGN.md` | `rust/crates/common/standards/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/statistics/RECONCILIATION-WORKING.md` | `rust/crates/common/statistics/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/statistics/STATISTICS-DESIGN.md` | `rust/crates/common/statistics/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/units/RECONCILIATION-WORKING.md` | `rust/crates/common/units/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/units/UNITS-DESIGN.md` | `rust/crates/common/units/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/common/rust/crates/common/valuation/RECONCILIATION-WORKING.md` | `rust/crates/common/valuation/docs/RECONCILIATION-WORKING.md` |
| `docs/reconciliation/common/rust/crates/common/valuation/VALUATION-DESIGN.md` | `rust/crates/common/valuation/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/kernel/ledger-core/LEDGER-DESIGN.md` | `rust/crates/kernel/ledger-core/RECONCILED-REQUIREMENTS.md` |
| `docs/reconciliation/kernel/ledger-core/assurance/failure_models/FAILURE-MODEL.md` | `rust/crates/kernel/ledger-core/docs/assurance/failure_models/FAILURE-MODEL.md` |
| `docs/reconciliation/kernel/ledger-core/assurance/qualification/QUALIFICATION-CRITERIA.md` | `rust/crates/kernel/ledger-core/docs/assurance/qualification/QUALIFICATION-CRITERIA.md` |
| `docs/reconciliation/kernel/ledger-core/assurance/safety_cases/FINANCIAL-SAFETY-CASE.md` | `rust/crates/kernel/ledger-core/docs/assurance/safety_cases/FINANCIAL-SAFETY-CASE.md` |
| `docs/reconciliation/kernel/ledger-core/assurance/threat_models/THREAT-MODEL.md` | `rust/crates/kernel/ledger-core/docs/assurance/threat_models/THREAT-MODEL.md` |
| `docs/reconciliation/kernel/ledger-core/assurance/traceability/REQUIREMENT-TRACEABILITY.md` | `rust/crates/kernel/ledger-core/docs/assurance/traceability/REQUIREMENT-TRACEABILITY.md` |
| `docs/reconciliation/kernel/ledger-core/conformance/backend_requirements/BACKEND-REQUIREMENTS.md` | `rust/crates/kernel/ledger-core/docs/conformance/backend_requirements/BACKEND-REQUIREMENTS.md` |
| `docs/reconciliation/kernel/ledger-core/conformance/compatibility/COMPATIBILITY-CONTRACT.md` | `rust/crates/kernel/ledger-core/docs/conformance/compatibility/COMPATIBILITY-CONTRACT.md` |
| `docs/reconciliation/kernel/ledger-core/conformance/contracts/CONFORMANCE-CONTRACT.md` | `rust/crates/kernel/ledger-core/docs/conformance/contracts/CONFORMANCE-CONTRACT.md` |
| `docs/reconciliation/kernel/ledger-core/conformance/portable_verification/PORTABLE-VERIFICATION.md` | `rust/crates/kernel/ledger-core/docs/conformance/portable_verification/PORTABLE-VERIFICATION.md` |
| `docs/reconciliation/kernel/ledger-core/specifications/formal/FINANCIAL-SEMANTICS.md` | `rust/crates/kernel/ledger-core/docs/specifications/formal/FINANCIAL-SEMANTICS.md` |
| `docs/reconciliation/kernel/ledger-core/specifications/formal/FORMAL-MODEL.md` | `rust/crates/kernel/ledger-core/docs/specifications/formal/FORMAL-MODEL.md` |
| `docs/reconciliation/kernel/ledger-core/specifications/invariants/INVARIANT-CATALOGUE.md` | `rust/crates/kernel/ledger-core/docs/specifications/invariants/INVARIANT-CATALOGUE.md` |
| `docs/reconciliation/kernel/ledger-core/specifications/mathematical_models/MATHEMATICAL-FOUNDATIONS.md` | `rust/crates/kernel/ledger-core/docs/specifications/mathematical_models/MATHEMATICAL-FOUNDATIONS.md` |
| `docs/reconciliation/kernel/ledger-core/specifications/proof_obligations/PROOF-OBLIGATIONS.md` | `rust/crates/kernel/ledger-core/docs/specifications/proof_obligations/PROOF-OBLIGATIONS.md` |
| `docs/reconciliation/kernel/ledger-core/specifications/protocols/COMMITMENT-PROTOCOL.md` | `rust/crates/kernel/ledger-core/docs/specifications/protocols/COMMITMENT-PROTOCOL.md` |
| `docs/reconciliation/kernel/ledger-core/specifications/state_transitions/STATE-TRANSITIONS.md` | `rust/crates/kernel/ledger-core/docs/specifications/state_transitions/STATE-TRANSITIONS.md` |
| `docs/trust-ci/dependabot.yml.md` | `.github/dependabot.yml.md` |
| `docs/trust-ci/workflows/WORKFLOWS-DESIGN.md` | `.github/workflows/WORKFLOWS-DESIGN.md` (merged) |
| `docs/trust-ci/workflows/cd-production.yml.md` | `.github/workflows/cd-production.yml.md` |
| `docs/trust-ci/workflows/cd-rollback.yml.md` | `.github/workflows/cd-rollback.yml.md` |
| `docs/trust-ci/workflows/cd-staging.yml.md` | `.github/workflows/cd-staging.yml.md` |
| `docs/trust-ci/workflows/ci-main.yml.md` | `.github/workflows/ci-main.yml.md` |
| `docs/trust-ci/workflows/docker-publish.yml.md` | `.github/workflows/docker-publish.yml.md` |
| `docs/trust-ci/workflows/docs/architecture/dependency_graph.md` | `.github/workflows/docs/architecture/dependency_graph.md` (merged) |
| `docs/trust-ci/workflows/docs/architecture/execution_model.md` | `.github/workflows/docs/architecture/execution_model.md` (merged) |
| `docs/trust-ci/workflows/docs/architecture/overview.md` | `.github/workflows/docs/architecture/overview.md` (merged) |
| `docs/trust-ci/workflows/docs/architecture/responsibility_boundaries.md` | `.github/workflows/docs/architecture/responsibility_boundaries.md` (merged) |
| `docs/trust-ci/workflows/docs/architecture/reusable_workflows.md` | `.github/workflows/docs/architecture/reusable_workflows.md` (merged) |
| `docs/trust-ci/workflows/docs/deployment/canary.md` | `.github/workflows/docs/deployment/canary.md` (merged) |
| `docs/trust-ci/workflows/docs/deployment/production.md` | `.github/workflows/docs/deployment/production.md` (merged) |
| `docs/trust-ci/workflows/docs/deployment/self_hosted.md` | `.github/workflows/docs/deployment/self_hosted.md` (merged) |
| `docs/trust-ci/workflows/docs/deployment/staging.md` | `.github/workflows/docs/deployment/staging.md` (merged) |
| `docs/trust-ci/workflows/docs/maintenance/adding_crates.md` | `.github/workflows/docs/maintenance/adding_crates.md` (merged) |
| `docs/trust-ci/workflows/docs/maintenance/adding_platforms.md` | `.github/workflows/docs/maintenance/adding_platforms.md` (merged) |
| `docs/trust-ci/workflows/docs/maintenance/adding_workflows.md` | `.github/workflows/docs/maintenance/adding_workflows.md` (merged) |
| `docs/trust-ci/workflows/docs/maintenance/updating_actions.md` | `.github/workflows/docs/maintenance/updating_actions.md` (merged) |
| `docs/trust-ci/workflows/docs/recovery/disaster_recovery.md` | `.github/workflows/docs/recovery/disaster_recovery.md` (merged) |
| `docs/trust-ci/workflows/docs/recovery/interrupted_deployment.md` | `.github/workflows/docs/recovery/interrupted_deployment.md` (merged) |
| `docs/trust-ci/workflows/docs/recovery/migration_failure.md` | `.github/workflows/docs/recovery/migration_failure.md` (merged) |
| `docs/trust-ci/workflows/docs/recovery/rollback.md` | `.github/workflows/docs/recovery/rollback.md` (merged) |
| `docs/trust-ci/workflows/docs/releases/candidate.md` | `.github/workflows/docs/releases/candidate.md` (merged) |
| `docs/trust-ci/workflows/docs/releases/distribution.md` | `.github/workflows/docs/releases/distribution.md` (merged) |
| `docs/trust-ci/workflows/docs/releases/provenance.md` | `.github/workflows/docs/releases/provenance.md` (merged) |
| `docs/trust-ci/workflows/docs/releases/retention.md` | `.github/workflows/docs/releases/retention.md` (merged) |
| `docs/trust-ci/workflows/docs/releases/signing.md` | `.github/workflows/docs/releases/signing.md` (merged) |
| `docs/trust-ci/workflows/docs/runners/hosted.md` | `.github/workflows/docs/runners/hosted.md` (merged) |
| `docs/trust-ci/workflows/docs/runners/isolation.md` | `.github/workflows/docs/runners/isolation.md` (merged) |
| `docs/trust-ci/workflows/docs/runners/resource_profiles.md` | `.github/workflows/docs/runners/resource_profiles.md` (merged) |
| `docs/trust-ci/workflows/docs/runners/self_hosted.md` | `.github/workflows/docs/runners/self_hosted.md` (merged) |
| `docs/trust-ci/workflows/docs/security/action_pinning.md` | `.github/workflows/docs/security/action_pinning.md` |
| `docs/trust-ci/workflows/docs/security/permissions.md` | `.github/workflows/docs/security/permissions.md` (merged) |
| `docs/trust-ci/workflows/docs/security/secrets.md` | `.github/workflows/docs/security/secrets.md` (merged) |
| `docs/trust-ci/workflows/docs/security/supply_chain.md` | `.github/workflows/docs/security/supply_chain.md` (merged) |
| `docs/trust-ci/workflows/docs/security/trust_boundaries.md` | `.github/workflows/docs/security/trust_boundaries.md` (merged) |
| `docs/trust-ci/workflows/docs/security/vulnerability_policy.md` | `.github/workflows/docs/security/vulnerability_policy.md` (merged) |
| `docs/trust-ci/workflows/docs/troubleshooting/build_failure.md` | `.github/workflows/docs/troubleshooting/build_failure.md` (merged) |
| `docs/trust-ci/workflows/docs/troubleshooting/deployment_failure.md` | `.github/workflows/docs/troubleshooting/deployment_failure.md` (merged) |
| `docs/trust-ci/workflows/docs/troubleshooting/missing_evidence.md` | `.github/workflows/docs/troubleshooting/missing_evidence.md` (merged) |
| `docs/trust-ci/workflows/docs/troubleshooting/required_check_pending.md` | `.github/workflows/docs/troubleshooting/required_check_pending.md` (merged) |
| `docs/trust-ci/workflows/docs/troubleshooting/workflow_startup_failure.md` | `.github/workflows/docs/troubleshooting/workflow_startup_failure.md` (merged) |
| `docs/trust-ci/workflows/docs/verification/evidence_contract.md` | `.github/workflows/docs/verification/evidence_contract.md` |
| `docs/trust-ci/workflows/docs/verification/mandatory_gates.md` | `.github/workflows/docs/verification/mandatory_gates.md` (merged) |
| `docs/trust-ci/workflows/docs/verification/readiness_assessment.md` | `.github/workflows/docs/verification/readiness_assessment.md` (merged) |
| `docs/trust-ci/workflows/docs/verification/skipped_tests.md` | `.github/workflows/docs/verification/skipped_tests.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/builds/applications.md` | `.github/workflows/docs/workflows/builds/applications.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/builds/containers.md` | `.github/workflows/docs/workflows/builds/containers.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/builds/native.md` | `.github/workflows/docs/workflows/builds/native.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/continuous_integration/flutter.md` | `.github/workflows/docs/workflows/continuous_integration/flutter.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/continuous_integration/go.md` | `.github/workflows/docs/workflows/continuous_integration/go.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/continuous_integration/infrastructure.md` | `.github/workflows/docs/workflows/continuous_integration/infrastructure.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/continuous_integration/rust.md` | `.github/workflows/docs/workflows/continuous_integration/rust.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/financial_verification/accounting.md` | `.github/workflows/docs/workflows/financial_verification/accounting.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/financial_verification/databases.md` | `.github/workflows/docs/workflows/financial_verification/databases.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/financial_verification/ledger.md` | `.github/workflows/docs/workflows/financial_verification/ledger.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/financial_verification/synchronisation.md` | `.github/workflows/docs/workflows/financial_verification/synchronisation.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/maintenance/dependencies.md` | `.github/workflows/docs/workflows/maintenance/dependencies.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/maintenance/registry.md` | `.github/workflows/docs/workflows/maintenance/registry.md` (merged) |
| `docs/trust-ci/workflows/docs/workflows/maintenance/repository.md` | `.github/workflows/docs/workflows/maintenance/repository.md` (merged) |
| `docs/trust-ci/workflows/documentation-import.yml.md` | `.github/workflows/documentation-import.yml.md` |
| `docs/trust-ci/workflows/iac-validate.yml.md` | `.github/workflows/iac-validate.yml.md` |
| `docs/trust-ci/workflows/library-ci.yml.md` | `.github/workflows/library-ci.yml.md` |
| `docs/trust-ci/workflows/observability.yml.md` | `.github/workflows/observability.yml.md` |
| `docs/trust-ci/workflows/registry-cleanup.yml.md` | `.github/workflows/registry-cleanup.yml.md` |
| `docs/trust-ci/workflows/release-automation.yml.md` | `.github/workflows/release-automation.yml.md` |
| `docs/trust-ci/workflows/repo-management.yml.md` | `.github/workflows/repo-management.yml.md` |
| `docs/trust-ci/workflows/security-scan.yml.md` | `.github/workflows/security-scan.yml.md` |
| `rust/crates/domains/identity/IDENTITY-DESIGN.md` | `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` (merged) |
| `rust/crates/domains/identity/src/lifecycle/reassessment.rs.md` | `rust/crates/domains/identity/src/lifecycle/reassessment/mod.rs.md` (merged) |
