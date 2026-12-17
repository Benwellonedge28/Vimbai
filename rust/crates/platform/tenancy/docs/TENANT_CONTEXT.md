# Tenant context

Proposed contract for `vimbai_tenancy`, against Vimbai commit `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Governing design: [TENANCY-DESIGN](../TENANCY-DESIGN.md) §§18–23, 29–31, 43 and 48–50. It does not describe a currently available API.

## Inputs and result

A context request names an operation and supplies untrusted selection hints for tenant, organisation or Book. Obtain caller identity and authentication evidence from Platform Identity, then resolve the current Book ownership classification, organisation scope and applicable membership facts from their authoritative owners. Tenancy owns the institutional binding and its freshness checks, not authentication or Book ownership. Conflicting hint and binding fail closed; no caller ID, header, cached role string or untrusted context object substitutes for owner evidence.

The resolved result carries principal and authentication reference, requested operation, authoritative tenant identifier, optional organisation and Book where applicable, ownership classification where a Book is targeted, applicable membership reference, and revision/freshness evidence from the participating authorities. Each revision is bound to its subject and owner; equality of two revision numbers from different authorities is meaningless. Explicitly distinguish a legitimately inapplicable Book/organisation from an unresolved one. Outside a Book operation, do not infer Book access from organisation context.

## Lifetime, isolation and consumption

Resolve classification before selecting a membership route. On an effect, recheck that the bound ownership and membership evidence still applies, within the owner's effect fence; if the binding changed or the fence is unavailable, stop without the effect and require a fresh resolution. Re-run permission and policy checks as applicable. A read projection or background message carries scoped references, not a transferable grant; caches and queues must be partitioned by authority, scope and relevant revision. Offline context is explicitly provisional or locally qualified for a named action under applicable policy; missing revocation visibility is never interpreted as fresh online evidence.

Keep unresolved, invalid, stale and mis-scoped evidence distinguishable for authorised diagnostics; the public response must not disclose another tenant's existence or membership records. Do not include credentials or sensitive membership attributes in diagnostics.

## Compatibility and acceptance

The pinned master documents existing organisation creation, membership and Book associations, with persisted `Organization` and `OrganizationMembership` kinds; this document neither renames them nor discards their records. In a later synthetic acceptance case, resolve an organisation-owned Book with active membership in its owning organisation, then advance the Book association before a requested mutation. The resolved context must not authorize any effect against either association using the old bound scope. A same-value revision echoed by a client does not change this result. No runtime verification is claimed.
