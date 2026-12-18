# Batch 108 explicitly specified readiness cases

58 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, workload/environment and candidate digest, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B108-01-A | [Qualify exact package and runtime binary](../infrastructure/docker/contract-Dockerfile.rust.md) | Sync candidate must bind exact route-catalog digest in its build evidence. |
| B108-01-B | [Qualify exact package and runtime binary](../infrastructure/docker/contract-Dockerfile.rust.md) | Worker without HTTP listener remains qualified only if synthetic worker execution succeeds independently. |
| B108-02-A | [Bind routing catalog to packaged gateway](../infrastructure/docker/contract-Dockerfile.gateway.md) | Same version label rebuilt with differing catalog yields different candidate evidence. |
| B108-02-B | [Bind routing catalog to packaged gateway](../infrastructure/docker/contract-Dockerfile.gateway.md) | Expected non-root gateway and exact catalog qualify in isolated test; healthy mismatched catalog does not. |
| B108-03-A | [Test SPA artifact separately from web health](../infrastructure/docker/contract-Dockerfile.flutter-web.md) | Deep link loads correct shell and every referenced asset from candidate digest. |
| B108-03-B | [Test SPA artifact separately from web health](../infrastructure/docker/contract-Dockerfile.flutter-web.md) | Health 200 but missing referenced application asset prevents web readiness. |
| B108-04-A | [Record composed runtime and actual storage provider](../infrastructure/compose/compose.yaml.md) | Engine health stays up with unavailable provider: storage verification reports failure independently. |
| B108-04-B | [Record composed runtime and actual storage provider](../infrastructure/compose/compose.yaml.md) | Matching launched four app roles with one unready dependency remains partial and not qualified. |
| B108-05-A | [Verify per-service mounted data and local exposure](../infrastructure/compose/compose.dev.yaml.md) | Write an admitted synthetic fixture in engine, cold restart and verify engine data. |
| B108-05-B | [Verify per-service mounted data and local exposure](../infrastructure/compose/compose.dev.yaml.md) | Identical mount path in sync does not expose engine's row when using separate local volumes. |
| B108-06-A | [Capture the backend actually exercised](../infrastructure/compose/compose.test.yaml.md) | Without with-database profile assert no database fixture ran and file fixture did. |
| B108-06-B | [Capture the backend actually exercised](../infrastructure/compose/compose.test.yaml.md) | Worker once returns success, but absent observed job result remains NotVerified. |
| B108-07-A | [Require observed telemetry from the exact candidate](../infrastructure/compose/compose.observability.yaml.md) | Metrics qualify only from allowed live targets and observed synthetic probe. |
| B108-07-B | [Require observed telemetry from the exact candidate](../infrastructure/compose/compose.observability.yaml.md) | Collector up with no trace export returns NotObserved for traces. |
| B108-08-A | [Prove sealed offline install independently of packaging](../scripts/make_offline_bundle.sh.md) | On matching offline test host perform synthetic startup, local save and cold readback. |
| B108-08-B | [Prove sealed offline install independently of packaging](../scripts/make_offline_bundle.sh.md) | Wrong architecture fails installation qualification even though unpack succeeds. |
| B108-09-A | [Constrain rollout to approved overlay inventory](../scripts/deploy.sh.md) | Extra preexisting unrelated deployment is untouched under qualified plan. |
| B108-09-B | [Constrain rollout to approved overlay inventory](../scripts/deploy.sh.md) | Rollout Ready at different actual image digest keeps release unqualified. |
| B108-10-A | [Represent skips and tools explicitly](../scripts/preflight.sh.md) | No Postgres runner yields NotRun for deployment-store tests. |
| B108-10-B | [Represent skips and tools explicitly](../scripts/preflight.sh.md) | Matching candidate and database with executed cases permit that lane only, not mobile or gateway qualification. |
| B108-11-A | [Bind actual archive bytes and backup mode](../scripts/backup_neo4j.sh.md) | Valid admin dump readback plus isolated load proves tested scope only. |
| B108-11-B | [Bind actual archive bytes and backup mode](../scripts/backup_neo4j.sh.md) | Runner created tar but scope artifact is absent: no restorable status. |
| B108-12-A | [Require actual isolated restoration evidence](../scripts/restore_neo4j.sh.md) | No supported loader means Blocked and target unchanged. |
| B108-12-B | [Require actual isolated restoration evidence](../scripts/restore_neo4j.sh.md) | Mismatched persisted IDs after isolated load prevents qualification despite success output. |
| B108-13-A | [Verify monitor targets against current overlay](../infrastructure/monitoring/prometheus.yml.md) | Rendered target not deployed yields MissingTarget independently of parser result. |
| B108-13-B | [Verify monitor targets against current overlay](../infrastructure/monitoring/prometheus.yml.md) | Observed fresh sample with approved labels qualifies that target only. |
| B108-14-A | [Require observed production image receipt](../docs/trust-ci/workflows/cd-production.yml.md) | Missing kubeconfig is NotRun. |
| B108-14-B | [Require observed production image receipt](../docs/trust-ci/workflows/cd-production.yml.md) | Healthy pods with mismatched digests block certification. |
| B108-15-A | [Propagate staging evidence by candidate digest](../docs/trust-ci/workflows/cd-staging.yml.md) | Build success without cluster config leaves deployment NotRun. |
| B108-15-B | [Propagate staging evidence by candidate digest](../docs/trust-ci/workflows/cd-staging.yml.md) | Changed staging image invalidates prior evidence even if tag is unchanged. |
| B108-16-A | [Preserve explicit rollback scope](../docs/trust-ci/workflows/cd-rollback.yml.md) | Blank compatibility request targets gateway only. |
| B108-16-B | [Preserve explicit rollback scope](../docs/trust-ci/workflows/cd-rollback.yml.md) | Healthy pod with wrong expected prior digest fails qualified rollback. |
| B108-17-A | [Report required matrix lane execution](../docs/trust-ci/workflows/ci-main.yml.md) | Empty Go matrix reports unexercised. |
| B108-17-B | [Report required matrix lane execution](../docs/trust-ci/workflows/ci-main.yml.md) | Flutter tests pass but missing APK does not qualify artifact lane. |
| B108-18-A | [Bind published image to tested candidate](../docs/trust-ci/workflows/docker-publish.yml.md) | Only gateway planned leaves Rust components unqualified. |
| B108-18-B | [Bind published image to tested candidate](../docs/trust-ci/workflows/docker-publish.yml.md) | Reused tag with new digest requires rerunning relevant gates. |
| B108-19-A | [Preserve active and recovery artifacts](../docs/trust-ci/workflows/registry-cleanup.yml.md) | Incomplete result list prevents proposed eligibility. |
| B108-19-B | [Preserve active and recovery artifacts](../docs/trust-ci/workflows/registry-cleanup.yml.md) | Older digest used for tested rollback stays retained. |
| B108-20-A | [Separate routine advice from release gates](../docs/trust-ci/workflows/repo-management.yml.md) | Invalid title reports advisory result only. |
| B108-20-B | [Separate routine advice from release gates](../docs/trust-ci/workflows/repo-management.yml.md) | Work under protected active status remains excluded under proposed policy. |
| B108-21-A | [Track independent scanner outcomes](../docs/trust-ci/workflows/security-scan.yml.md) | Missing SARIF from required Trivy lane is held pending evidence, not Pass. |
| B108-21-B | [Track independent scanner outcomes](../docs/trust-ci/workflows/security-scan.yml.md) | Observed audit result identifies candidate and policy disposition independently of build result. |
| B108-22-A | [Verify traffic readiness and metrics exposure independently](../infrastructure/kubernetes/base/api-gateway.yaml.md) | Root passes but expected authorization dependency unavailable: protected traffic not ready. |
| B108-22-B | [Verify traffic readiness and metrics exposure independently](../infrastructure/kubernetes/base/api-gateway.yaml.md) | Rendered exposure inventory must match approved scope before activation. |
| B108-23-A | [Verify actual selected datastore path](../infrastructure/kubernetes/base/calculation-api.yaml.md) | Calculator responds but store unavailable: persistence capability Blocked. |
| B108-23-B | [Verify actual selected datastore path](../infrastructure/kubernetes/base/calculation-api.yaml.md) | Matching staged datastore proves fixture round-trip on selected backend only. |
| B108-24-A | [Keep sync delivery distinct from posting](../infrastructure/kubernetes/base/sync-server.yaml.md) | Wrong Book evidence refused despite health passing. |
| B108-24-B | [Keep sync delivery distinct from posting](../infrastructure/kubernetes/base/sync-server.yaml.md) | Authorized retry reads one original outcome; no new journal is inferred. |
| B108-25-A | [Fence replacement around original job claim](../infrastructure/kubernetes/base/worker.yaml.md) | Old worker loses acknowledgment after job result: replacement resolves original owner receipt. |
| B108-25-B | [Fence replacement around original job claim](../infrastructure/kubernetes/base/worker.yaml.md) | No independent completion evidence means not ready for job acceptance. |
| B108-26-A | [Verify effective selector membership](../infrastructure/kubernetes/base/pod-disruption-budgets.yaml.md) | Selector matches no active workload: no availability claim. |
| B108-26-B | [Verify effective selector membership](../infrastructure/kubernetes/base/pod-disruption-budgets.yaml.md) | One ready replica and required minimum two stops qualified drain readiness. |
| B108-27-A | [Verify local image inventory explicitly](../infrastructure/kubernetes/overlays/development/kustomization.yaml.md) | Remote gateway is explicit in render evidence; development is not fully offline. |
| B108-27-B | [Verify local image inventory explicitly](../infrastructure/kubernetes/overlays/development/kustomization.yaml.md) | Qualified local image set is development-only and not reusable as production evidence. |
| B108-28-A | [Check wildcard patch and environment isolation](../infrastructure/kubernetes/overlays/staging/kustomization.yaml.md) | A newly matched deployment changes patch scope and requires review. |
| B108-28-B | [Check wildcard patch and environment isolation](../infrastructure/kubernetes/overlays/staging/kustomization.yaml.md) | Live staging datastore not scoped to staging blocks qualified readiness. |
| B108-29-A | [Verify effective production configuration and rollout](../infrastructure/kubernetes/overlays/production/kustomization.yaml.md) | Unresolved mutable image reference blocks immutable release. |
| B108-29-B | [Verify effective production configuration and rollout](../infrastructure/kubernetes/overlays/production/kustomization.yaml.md) | Desired replicas healthy but effective configuration unverified leaves that gate NotRun. |
