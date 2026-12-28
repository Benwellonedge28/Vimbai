# Domain Identity integration

**Status:** Proposed design; not a cross-crate interface freeze.  
**Baseline:** Vimbai commit `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`.  
**Authority:** [Platform Identity Design](../PLATFORM-IDENTITY-DESIGN.md), §§7–8, 13, 33–34, 36, 43–44, 54, 62–64 and 79–80; [Domain Identity Design](../../../domains/identity/DOMAINS-IDENTITY-DESIGN.md), §§2–5.

Platform principals and economic participants have separate identity namespaces and lifecycles. A human platform principal can authenticate without an economic identity link; devices, workloads and service principals do not become economic participants by asserting a name. Conversely, verification of a person or organization for economic purposes does not create a platform account, session, MFA exemption or entitlement.

## Purpose-bound association

The association is optional and resolved only across authorized owner interfaces. A conceptual association binds:

- The platform principal and its authentication authority, and a separately resolved Domain Identity subject reference, with exact issuer and isolation/tenant context as applicable.
- The approved purpose and scope, a versioned association/evidence reference, origin and current validity or revocation state.
- The current authentication evidence or request reference needed for the proposed use, not credential hashes, government documents, KYC images, raw provider assertions or bearer secrets.

These are roles and invariants, not declarations of deployed fields or an instruction to create another identity store. Domain Identity and applicable compliance owners determine legal/economic status and verify underlying evidence. Security controls protective conditions; Tenancy and Access Control own membership and permissions. Application coordinates those authority calls rather than letting either identity crate write into the other's namespace.

| Input and transition | Required outcome |
|---|---|
| Current authenticated actor requests a link under an approved scope and purpose | Independently resolve exact platform and economic references, verify linking authority and evidence, and use the designated owner transition. A preview or supporting document is not a durable association. |
| Matching email, government ID text, organization name, provider subject string or inferred profile | No automatic association. Issuer/scope evidence and the authorized owner decision are mandatory; rediscovery or matching visible text is not proof. |
| Link is absent, denied, revoked, too stale, or unresolved while offline | An application that does not require it may continue under separate valid authentication and authorization; a use requiring the link remains denied, pending or deferred by its controlling policy. Do not synthesize assurance. |
| Association retired, domain subject changed, or linked account suspended | Revalidate the exact reference and current owner state. No automatic replacement link; neither owner silently migrates the other's records, and the previous reference grants no continuing entitlement. |
| Allowed protected action follows a successful association lookup | The current policy, membership, resource and transaction owners still gate serving and effects. Association does not unlock encrypted Books, authorize syncing or reopen a ledger operation. |

## Verification examples

- Validate platform login with no associated participant; ensure required economic proof still fails on an independently scoped protected action. Validate an already verified Domain Identity subject without platform authentication; it gets no login or session.
- Two external authorities publish the same subject string and two participants have the same display name: neither causes auto-linking or reveals the other record. Capture owner calls and redacted result categories, not personal evidence.
- Revoke the association after authorization checks but before protected use: require the governing owner to reject stale evidence, check zero unauthorized effects and retain original operation identity if an independent effect had already been dispatched.

The pinned Domain Identity design establishes the separation, not a qualifying production association interface. Do not replace or expand Domain Identity behavior here. See [Responsibility boundaries](RESPONSIBILITY_BOUNDARIES.md) and [Verification](VERIFICATION.md).
