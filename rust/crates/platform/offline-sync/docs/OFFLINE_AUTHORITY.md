# Offline authority

Proposed contract, not available behavior, at Vimbai baseline `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Governing [OFFLINE-SYNC-DESIGN](../OFFLINE-SYNC-DESIGN.md) §§13–15, 17, 54–57, 67 and 75–78.

## Scope and decision

Offline Sync consumes Identity-authenticated principal and replica/device references, Tenancy/Books scope bindings, Access Control permission and Security's protective decision or explicitly delegated offline authority. Authoritative references are evaluated for the exact operation, Book and organisation, replica, coverage, relevant device/key binding, authority epoch and expiry or other freshness condition as required by the policy. A transport handshake, encryption success, cache row or user-supplied scope cannot supply these facts. Use approved trust/encryption providers, not a parallel key or identity authority. Obtain Tenancy evidence through application composition or an established interface, not a reverse concrete dependency to complement the existing Tenancy-to-Sync compatibility edge.

Classify disconnected operations as locally permitted for the precise action, provisional pending current authority, or refused. Only explicit authority permits local application; a provisional record may be staged only if policy permits staging, cannot increase user privileges, and cannot appear as an authorised remote application or a committed financial effect. Lacking trustworthy evidence or freshness cannot default to online-equivalent permission. Offline financial finality belongs solely to the applicable authoritative Ledger path and qualified deployment, not an Offline Sync decision or queue. A ciphertext relay cannot emit domain validation.

## Reconnect and revocation

Before forwarding for protected application, recheck policy, scope and current revocation evidence, including affected device, credential, membership and replica effects. Fence obsolete authority and stop new unauthorised replication once revocation is known. Retain reasoned, scoped pending/quarantine evidence under applicable policy; resolve existing results using original operation identity rather than minting a replacement. Do not assert instant knowledge across partitions or retroactive erasure of previously copied plaintext. Key changes protect only applicable future operations and require current owner evidence.

In a future synthetic acceptance case, allow local provisional staging under a qualified offline policy, disconnect and introduce an authority epoch change before reconnect. Independent authority evidence at reconnect must prevent promotion or new delivery under the obsolete epoch, leave any posted financial outcome unmodified, and preserve scoped reconciliation evidence without exposing replay payload or key material. Separately demonstrate the unchanged-authority route retains eligible local work. No workflow or runtime verification was run.
