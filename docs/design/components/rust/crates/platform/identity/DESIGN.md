# Identity crate — integration contract
Status: D2 candidate; target D4; unclaimed local design. Source commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. lib.rs blob 491486e9860d51f01bded373ca28700e6c6466b7.

## Authority and dependencies
Own authentication evidence, account credentials, factor lifecycle, provider trust and session state. Financial identity remains in domains/identity; authorization remains RBAC/ABAC; Book ownership remains tenancy/storage. Do not use Book membership as a substitute for authentication identity. Personal accounts need no registered organization. Canonical principal is deployment authority plus stable subject; organization membership is a separately verified relation. Exact shared ID types pending source reconciliation.

## Integration sequence
1. Validate configuration, clock, entropy, key provider and durable transaction adapter before accepting authentication.
2. Resolve principal through unique normalized login index or registered provider subject mapping. Unknown login performs equivalent bounded password verification work; ambiguous identifiers refuse.
3. Verify credentials using password, JOSE or SAML owner; never accept caller-provided verification flags. Capture credential, provider and policy revisions.
4. If required factor is outstanding, persist a purpose-bound challenge, not an access grant. MFA and recovery consume evidence exactly once.
5. In a serializable transaction recheck account status and revisions, consume challenge/replay evidence, issue session verifier and append audit outbox. Return bearer only after commit. Conflict retries require fresh evidence or idempotent receipt; never repeat a consumed challenge.
6. Each protected request validates session and current revocation/revision state, then delegates Book authorization to the enforcement boundary. No embedded role list alone grants access.

## Failure and deployment
Local authority operates independently; no compulsory central provider. Offline grants are bounded by local policy and cannot assert knowledge of remote revocations. Unknown remote trust state blocks operations requiring fresh evidence. Isolate per deployment/principal workload budgets; rate limit credential verification without global lockout. Restore must not resurrect consumed recovery codes or revoked sessions; require monotonic security epoch or invalidate restored grants. Never log credentials. Safe Rust first-party code; dependencies audited separately.

## Migration
Keep legacy wire fields only as projections. Inventory every consumer before restricting exports. Reject missing token purpose, invalid MFA, ambiguous login and stale privilege evidence; do not offer insecure fallback. Preserve compatible bcrypt verification; upgrade after successful proof. Move plaintext legacy factor material into protected storage or require verified re-enrolment. Rollback cannot reactivate insecure authentication.

## Acceptance
I1 independent deployment authenticates without central network. I2 personal principal without organization can authenticate. I3 MFA-pending grant cannot authorize Book access. I4 concurrent challenge redemption yields at most one success. I5 revocation between verification and commit prevents grant. I6 transaction failure emits no usable bearer. I7 audit outbox survives restart. I8 cross-organization access denied without membership. I9 restored snapshot cannot revive revoked grant. I10 resource exhaustion isolates unrelated principals. I11 legacy bcrypt account remains usable. I12 insecure legacy MFA tests replaced with rejection tests.

D4 blocked by actual adapter transactions, consumer audit, shared ID types, nested instructions, test inventory and dependency review. No freeze or runtime evidence claimed.
