# Platform identity verification and acceptance

**Status:** Design-only evidence plan. All proposed verification is **Not Run**; no D4 or production readiness claim.  
**Baseline:** Vimbai commit `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`.  
**Authority:** [Platform Identity Design](../PLATFORM-IDENTITY-DESIGN.md), §§23–25, 34, 51–61, 65–70, 74–77, 79–80 and 85–90.

## Evidence protocol

Use synthetic principals, factor material and issuer keys. For each run record commit/build identity, enabled profile/flags, owning adapters and policy generation, deterministic trusted time, fixture version, independently expected result, observed response and durable/effect trace. Distinguish a matching refusal from a fixture that never reached the intended guard. Retain redacted evidence with scoped audience and no reusable credentials, factors, tokens or personal data. Unit verification alone cannot close a call-site, storage or end-to-end gate.

| Gate | Required exercises and observable oracle |
|---|---|
| Local accounts and migration | Existing username/email sign-in succeeds with correct bcrypt under current policy; invalid and unresolved identities do not disclose account existence beyond approved behavior. Suspended account refuses authenticated access. Rehash only after valid verification through the owning transition; preserve account ID and fail closed on interrupted migration. |
| MFA, challenges, recovery | Malformed and well-formed invalid factor attempts never issue evidence or access sessions. Valid TOTP with fresh matched step completes once; replay of that step, expired/cross-principal challenge and reused recovery code fail. Start two concurrent completions against one valid single-use proof and inject lost acknowledgment; at most one authoritative success and one effect. Check both consumed state and issued sessions/evidence, not just returned status. |
| Sessions and tokens | Check absolute/idle expiry, rotation, revocation, rejected stale sessions and purpose mismatch (MFA continuation versus access). Wrong audience, issuer, disallowed algorithm or invalid signature must not authenticate. A token with formerly valid permissions fails when the current policy removes them; record actual protected action counts. |
| Federation and linking | Validate trusted issuer/configuration with scoped keys. Untrusted discovery, unsupported signature profile or inactive authority cannot mint a session; same subject from another issuer does not resolve to the original principal. Unauthorized linking and forged assurance are rejected without leaking actor identities. |
| Offline and resource boundaries | Exercise qualified local evidence under approved bounds, missing remote authority, and reconnect after revocation. Unknown freshness stays unknown; no upgraded remote action. An authenticated but unauthorized actor cannot open a protected Book, decrypt its bytes, or publish ledger effects. |
| Durability, ordering and recovery | Inject interruption before and after challenge/session persistence, event publication, and authoritative protected-operation handoff. Reconcile unknown outcomes under the original operation, preserve retry safety, and show no duplicate factor spend or unauthorized side effect. Compare storage observation with service replies and recovery traces. |
| Safe Rust, compatibility and exposure | Verify the workspace/feature boundary and actual gateway/runtime call sites. Check logs, audit exports, error bodies and diagnostics for forbidden raw secrets. Report resource limits and measured performance separately for each qualified deployment. Do not retain the legacy MFA bypass in any compatibility profile. |

## Blocking evidence and closure rule

At the pinned revision [`mfa.rs`](../src/mfa.rs.md) retains legacy acceptance behavior and a test asserting it. That test is evidence of a blocking gap, not acceptance. The corrected reference and gateway/runtime routes must use actual factor verification and single-use consumption; independently instrument both protected resource effects and identity state changes. The pinned lookup did not find `rust/crates/domains/security/SECURITY_CONTRACT.md` at that path. Obtain the controlling contract and verify real bindings before interface freeze, even if isolated fixtures succeed.

D4 requires approved ownership boundaries, per-file contracts, qualified provider/crypto/clock and storage bindings, accepted migration and cross-crate evidence and closure of architectural blockers. Production acceptance is a separate decision on executed evidence for the intended deployment; stale or scope-mismatched results are not reusable. Record each unrun, failed or blocked gate explicitly rather than inferring readiness from documentation or a build.
