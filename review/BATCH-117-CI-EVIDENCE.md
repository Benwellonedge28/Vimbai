# GitHub Actions handoff: distinguish green jobs from cutover evidence

## Pinned workflow findings

| Current companion | Observed at the pinned source revision | Proposed qualification contract |
|---|---|---|
| [Main CI](../docs/trust-ci/workflows/ci-main.yml.md) | Go ingestion uses a change-inventory condition; Flutter test and debug APK build are distinct steps. | A skip proves neither profile incompatibility nor profile success. If a case is required by impact, run it or record Blocked with exact inputs. |
| [Rust library CI](../docs/trust-ci/workflows/library-ci.yml.md) | Runs xtask safety, formatting, clippy, builds local/sync executables, then workspace tests with a Postgres service. | Keep Rust safety and workspace test gates. Record exact fixture, runtime/backend used and owner observation; workspace green is not a per-case gate receipt. |
| [Documentation import](../docs/trust-ci/workflows/documentation-import.yml.md) | Conditional on default branch in the checked job. | Document ingestion, link integrity and original clause equivalence are separate evidence. |
| [Staging](../docs/trust-ci/workflows/cd-staging.yml.md) and [production](../docs/trust-ci/workflows/cd-production.yml.md) | Deployment is conditional on kubeconfig; publishing and mutable `:latest` can occur independently. | A successful workflow with skipped deployment cannot attest a target. Use resolved immutable image, deployment config and live health/effect observations at the actual target. |
| [Rollback](../docs/trust-ci/workflows/cd-rollback.yml.md) | Operator supplies a prior version tag; image-switch and verification steps are conditional. | Version change is not equivalent to data rewind. Require G15 preflight, evidence that the prior image can read the current schema and cut, and proof there is only one admitted writer. |

## Integration sequence

1. Resolve applicable cases for the reviewed candidate by joining changed pinned paths to the verified register and owner mapping. Any changed path with unknown owner, dependency or protected impact is reviewed before reducing the matrix. Required applicability is committed before execution and reviewed by a distinct owner; disabled checks are not implicitly out of scope.
2. Emit one evidence record per required case, ingress, target/profile and backend tuple. Bind commit, workflow revision, lock digest, candidate digest, configuration, fixture digest and evidence schema. Collect from isolated jobs with no deployment credentials or real records. Existing Security tests for legacy compatibility, concurrent revocation and journal bindings are partial regressions. Advisory security scans and non-authoritative reports do not stand in for required effect evidence.
3. Aggregate exact tuples from this run. Reject missing results, conflicting duplicate tuples, stale candidate IDs, incorrect backend, redacted-away required hashes, unexpected skip, or invalid declared outcome. Keep valid duplicate transport delivery idempotent only when it resolves to the same declared evidence record. Planned or skipped checks must not emit Passed.
4. Stage verifies the resolved image/configuration and collects separate health, route, data ownership and effect receipts. Production remains blocked unless its approved target and policy satisfy the same bindings. Use protected, separately approved admission for deployment, not evidence production.
5. Demonstrate the aggregator behavior with an entirely synthetic complete set and then drop one tuple, swap one digest, mark a required case skipped and submit conflicting duplicate observations. Only the exact valid set can qualify that synthetic profile; this cannot certify production.

Status: design only. No workflows, branch settings, credentials, deployments or test results changed by this ZIP.
