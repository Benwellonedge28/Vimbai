# End-to-end security

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Trust and enforcement
Deny by default at every trust boundary. Authenticate human and workload identities; authorize each operation against scoped policy and current revision. Separate identity, policy, key and ledger authorities. Use authenticated encrypted transport, encryption at rest, and end-to-end encryption where processing permits; authorized plaintext processing must be explicitly bounded. Use vetted cryptographic implementations, algorithm identifiers and migration policies; never invent cryptography. Safe Rust for Rust implementation, with external platform boundaries audited.
## Threat model
Address malicious tenants, compromised devices, insiders, replay, injection, dependency compromise, stolen keys, ransomware and network attackers. Validate untrusted input before domain execution; prevent secret logging; isolate extensions and AI tools from posting authority. Require signed artifacts, dependency provenance and vulnerability response. Audit records must be tamper-evident, scoped and retention-aware.
## Lifecycle
Provision local trust root, issue scoped credentials, rotate and revoke, quarantine compromised workloads, preserve evidence, recover with independent verified backups. Key loss and revocation have explicit outcomes; never bypass authorization to recover. Security policy is versioned and locally operable.
## Verification
Cross-tenant negative tests, replay tests, fuzzing, secret scanning, dependency verification, key rotation, compromised credential revocation, restore drills and independent penetration review. No security guarantee is established by this draft.
