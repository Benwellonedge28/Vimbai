# Tenant access resolution

Proposed contract for `vimbai_tenancy` at Vimbai baseline `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Governing design: [TENANCY-DESIGN](../TENANCY-DESIGN.md) §§18–23, 37, 39 and 48–51. This contract consumes [Tenant context](TENANT_CONTEXT.md), not another authorisation engine.

## Decision procedure

| Authoritative current Book mode | Membership evidence required | If evidence cannot establish eligibility |
| --- | --- | --- |
| Organisation-owned | Active membership of the authenticated principal in the exact owning organisation | Refuse or report indeterminate; never try direct Book membership as a fallback |
| Independent | Active direct membership of the authenticated principal in the exact Book | Refuse or report indeterminate; unrelated organisation membership grants nothing |
| Unknown or inconsistent | No route | Refuse or report indeterminate, with nondisclosing public response |

Tenancy yields scoped eligibility, refusal, or indeterminate evidence; it does not return authority to mutate. The logical enforcement order is Platform Identity authentication → Tenancy eligibility → Access Control permission → Security decision and obligations → application coordination → authoritative domain/kernel effect. A security denial, incomplete required obligation, wrong/absent operation permission, or invalid domain invariant blocks the requested effect even when eligible. Protected read, write and recovery are distinct decisions with their own admission evidence; a general API doorway result cannot substitute for any of them. At the effect boundary bind the exact operation, Book mode, membership evidence and revisions to current owner state; stale evidence never broadens permissions.

## Compatibility and decision evidence

Pinned `src/access.rs` shows ordinary `allows` and distinct protected admission paths; ordinary legacy fallback is observed, not approved target policy. Preserve independent Book membership and existing record compatibility while migrating callers to explicit ownership classification. Inventory callers and explicitly scope any still-supported pre-migration behavior; do not route protected operations through it and do not call the target contract complete while such fallback remains on target paths. Do not add a parallel Sync-owned institutional decision.

Authorised evidence binds requested operation, authenticated principal, selected membership route or refusal, closure of required fences, and referenced Access Control/Security/owner results. Report public refusal uniformly where granular reasons could disclose existence. Later design acceptance: vary only the organisation membership from active to absent while leaving direct Book membership active for an organisation-owned Book. Eligibility changes to refusal; no protected fallback, writes or extra tenant information. Change owner classification to independent in a separate fixture and prove the intended direct membership route survives. No tests have run.
