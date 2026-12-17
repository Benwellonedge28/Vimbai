# Batch 105: migration fidelity, activation and rollback

Design only at [pinned Vimbai source](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d). This proposed protected profile supplements existing commands and evidence without enabling an actual migration. All specified runtime cases are **NotRun**.

## Source observations to preserve

Store Move checks adapter capabilities and detects occupied targets before its guarded copy, and refuses Neo4j as destination. It reads a dump for planning and a separate dump when copying; each list is bounded by the supplied per-kind cap. A matching bounded comparison is useful legacy evidence, not one complete immutable cut. CLI optionally writes its text receipt after the move and may return failure at that point despite preceding writes. The current rehearsal marker is not independent evidence of target isolation. Database dump already invalidates restored authenticated sessions, restores eligible device enrollments under device-specific rules, and marks selected restored workflow evidence while stripping admission material. Preserve intentional changes as a versioned manifest, not silent byte differences. The existing schema chooser explicitly supports Verify, defaults to Apply and treats unreadable negative version as new in the legacy path; the protected profile must not infer a fresh store from unknown metadata. The offline schema scanner is static written-column coverage and not evidence of SQLite upgrade/concurrency behavior.

## Qualified state machine and authority

| Stage | Required inputs | Durable output and forbidden effect |
|---|---|---|
| Planned | MoveId, immutable ScopeSet, pinned build/schema/mapping/domain policy revisions; endpoint capabilities | Reviewed MovePlan; no business writes, no target creation by this protected verifier, no route changes. |
| Exported | Source cut token, per-kind completion evidence, exact per-record identity and content, expected ends of streams | Stable manifest with original evidence, declared transformation rules and digests. Do not fill missing teams, claims, currencies or fields. |
| Staged | Nonserving target, scoped write fence/reservation, last committed checkpoint and manifest identity | Each committed chunk has known source span, digest and target generation. A lost response resumes same chunk; no duplicate operation ID or new business event. |
| Verified | Target content and family readback, reconciliation evidence from each accountable owner, offline/schema compatibility | Persist parity verdict binding exact source cut, target generation, all gate outcomes and independently observed authority status; matches in totals alone are insufficient. |
| Activated | Authorized activation request, matching Verified receipt, final covered source watermark and expected route generation | New active route and fencing epoch published once; old writers cannot commit. If backend cannot provide an equivalent single authority, fail closed. |
| Held or recovered | Symmetric effect accounting after uncertain outcome, protected fallback compatibility and observed previous/current routes | Before target admits business writes, return to old route only with compatible reader/writer evidence. Once target writes are accepted, hold writes or roll forward and preserve newer authoritative history. Never rewind by restoring a stale archive. |

## Implementation requirements

The move identity is tenant/scope-bound and immutable. Bind receipts to operation kind, scope, version, input digest and deciding component. Original Book, user, journal, event and correlation IDs remain distinguishable through idempotent mapping. Every transformation has explicit source and target type, versioned owner, reason, and independent proof that current authority is still valid; restorable custody does not confer active grants. Data compare must pair exact identities, normalize only declared compatibility differences, and verify ordered relationships, distinct record cardinality, exact amounts by currency and original period evidence. Keep approve/deny decisions and retained read-only history. Redact transport credentials and private source content in operator receipts without dropping protected identifiers needed for verification.

Activation requires the final source watermark to match proof and one trusted generation to fence both routes; an isolated shadow read or prior rehearsal never activates production. Pre-activation exact replay returns original outcome; changed plan, schema or mapping requires a new approved run and cannot overwrite an earlier one. Do not regenerate previously accepted journal or dispatch effects as part of migration. No private record copied for this design exercise. No tests run; first-party implementation must remain safe Rust with per-file contracts.

Run the [cross-owner cutover acceptance cases](BATCH-105-CROSS-OWNER-SCENARIOS.md) in addition to the per-file tests when qualifying an adapter. Fixtures must use synthetic data and verify real outcomes at the declared commit boundary.
