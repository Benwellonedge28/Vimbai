# Account regression reconciliation
Source accounts.rs blob bbe48512ca0bedd68a525eb2926fd070c80cd8b1; remaining characters 26000 onward inspected in this batch, completing earlier contiguous review. MFA tests reviewed in Batch 366.

Status: D2 candidate; target D4. Local unclaimed design draft. Source commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Authority: identity crate DESIGN.md and integration-audit.md; production behavior is owned by the corresponding implementation contracts, not fixtures. Safe Rust first-party tests. No tests executed in this batch.
## Migration matrix
Retain bcrypt compatibility verification but change new-hash format assertion to policy-selected algorithm. Retain case-insensitive legacy lookup only under explicit canonicalization migration; test ambiguous username/email collisions and transactional uniqueness. Replace immediate-active assumption with deployment registration policy; no mandatory email for sovereign local accounts. Retain generic invalid-credential response; measure unknown-account and wrong-password workload under equivalent budgets. Preserve inactive-account denial. MFA-required account must receive only a challenge, not an access credential. Replace fixed TTL assertions with explicit policy fixtures; preserve seconds on JWT wire. Replace five-role and 22-capability completeness assertions with versioned legacy seed tests and extensible RBAC authority checks. Replace legacy MFA acceptance test with valid TOTP vector plus invalid numeric code rejection. Do not silently re-enable insecure legacy routes.
## Acceptance
1. Legacy bcrypt account verifies and upgrades atomically when policy permits.
2. Concurrent registrations cannot create duplicate canonical identifiers.
3. Unprivileged registration cannot assign privileged roles.
4. Missing or unknown token purpose is rejected.
5. Suspended accounts cannot obtain sessions.
6. MFA challenge is single-use and cannot access business routes.
7. Custom capabilities resolve through RBAC rather than a fixed list.
8. Wrong numeric MFA code never authenticates.
9. Recovery redemption races produce exactly one success.
10. Migration tests preserve valid existing accounts without preserving bypasses.
## Dependencies and blockers
Accounts, password, MFA, recovery, session and RBAC contracts; actual API routes and storage transaction capabilities pending. Test changes require explicit security migration review; no execution performed.
