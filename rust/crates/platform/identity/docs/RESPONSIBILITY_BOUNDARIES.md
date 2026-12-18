# Platform identity responsibility boundaries

**Status:** Proposed design; implementation and readiness verification are pending.  
**Baseline:** Vimbai commit `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`.  
**Authority:** [Platform Identity Design](../PLATFORM-IDENTITY-DESIGN.md), §§6–9, 34, 54–56, 62–65 and 79–80.

Platform identity (`vimbai_sso`) answers **who or what authenticated, by which method, when and under what limits**. It owns platform principals and accounts, credential verification and factor lifecycle, authentication challenges, sessions, authentication tokens, authentication federation and recovery execution. A successful authentication is one input to a protected operation, not that operation's permission, decryption grant or commit receipt. The existing crate is the implementation target; do not add a competing authentication service.

| Decision or evidence | Owner | Platform identity boundary |
|---|---|---|
| Platform principal, account status, credential/factor state, challenge and session | Platform identity | Verify within the exact authority, principal and scope. Publish only authoritative authentication facts after completing the owning state transition. |
| Legal/economic participant, legal ownership, KYC/KYB and economic identity assurance | Domain Identity and applicable Compliance authority | Accept only needed approved, purpose-bound references from their owners. Do not infer identity or compliance from login attributes. |
| Assurance, step-up, protective policy, cryptographic/key policy | Security | Bind applicable requirements to the authentication attempt. Report verified evidence; do not mark a protected action allowed or issue keys. Normal expiry, proof of revocation and unavailable authority are distinct cases. |
| Roles, attribute authorization, organizational membership | Access Control (RBAC/ABAC) and Tenancy respectively | Supply the authenticated subject and evidence, not a role grant, trusted capability from legacy token claims, or membership mutation. Owners re-evaluate current scope. |
| Book lifecycle, resource access and file/key custody | Books, Access Control, Security and approved crypto/storage owners, according to their responsibilities | No unlock or decryption on login alone. Authentication can be necessary without being sufficient to open, transfer or modify any Book. |
| Content, OCR and extraction | Documents and Multimodal respectively | Identity may attest a requesting subject, not validity, lineage, or ownership of document contents. |
| Postings, ledger services and financial reporting | Ledger Core, Ledger Services, Accounting and Reporting respectively | Do not create postings, authorize ledger operations or manufacture a settlement receipt. |
| Durability, offline transport, events and orchestration | Database adapters, Offline Sync, Platform Events and Application respectively | Identity owns facts and lifecycle; these owners implement their own publication and storage gates. |

## Cross-boundary ordering

1. Application binds request intent, target, claimed scope and trusted ingress context. Platform identity resolves the principal with minimal disclosure, verifies required factors under the current approved requirements, and records only completed evidence.
2. Security evaluates assurance and protective requirements using that evidence. Tenancy and Access Control verify current organizational relationships and scoped permission. Missing, stale or conflicting facts cannot become permission; return the owning denial, step-up or unresolved disposition.
3. The resource owner gates any allowed action, and the transaction owner alone decides publication. A remote acknowledgment, authentication event or a successful Book-sign-in prompt is not settlement. Where an effect may already have happened, consult its original authoritative decision rather than replaying it as a fresh action.

Existing native modules for local accounts, provider federation, sessions, tokens, password and factor handling must be reconciled into one lifecycle per authority, not deleted or redeployed under a duplicate crate. Preserve supported standalone/self-hosted, hosted, enterprise and offline operation where independently qualified. Token permission fields retained for compatibility must not widen current access. Depend only on explicit owner interfaces; the pinned lookup did not find `rust/crates/domains/security/SECURITY_CONTRACT.md` at that path, so exact interface binding and a D4 freeze remain blocked pending verification.

See [Domain Identity integration](DOMAIN_IDENTITY_INTEGRATION.md), [Authentication model](AUTHENTICATION_MODEL.md) and [Verification](VERIFICATION.md).
