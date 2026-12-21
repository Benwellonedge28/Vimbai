# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the network-membership and exposure qualification projection for a single installation against owner-approved logical topology; it owns neither packet rules nor provider admission. Authority remains with Compose network topology owner, host network owner and canonical Security. Exact planned location `infrastructure/compose/docs/security/NETWORK_SEGMENTATION.md`; [pinned master](../../COMPOSE-DESIGN.md#L2955) line 2955 and contextual lines 974–1004, 1187–1190.

Proposed decision: Use the master's logical separation of approved ingress, private application, restricted database and optional observability groups. Permit only owner-verified service communication scope; ordinary public database exposure and implicitly shared installation networks do not qualify. Host firewall controls remain separate. This technical design projection derives from the already documented master constraints; no new owner-policy choice is asserted. Actual deployment decisions and evidence still require their authoritative owner.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [infrastructure/compose/contracts/NETWORK-CONTRACT.md](../../contracts/NETWORK-CONTRACT.md) — SHA-256 `4bebf626980720a12fcbbf4420011322ddc8e0a7ca66d580d85afef12e0cc6b3`
- [infrastructure/compose/contracts/INSTALLATION-ISOLATION-CONTRACT.md](../../contracts/INSTALLATION-ISOLATION-CONTRACT.md) — SHA-256 `f4b4fb8727b81747544ab6538d9512a7950b3541eb40c3be3c3eb73ddb5e4bf7`
- [infrastructure/compose/contracts/COMPOSE-SECURITY-CONTRACT.md](../../contracts/COMPOSE-SECURITY-CONTRACT.md) — SHA-256 `fe579e033e1f7657dcfa17da495e75353dc0b2cdbec24abdd2ed8a997ea62433`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

Desired membership and observed connectivity are separate, and logical Compose segmentation cannot imply complete host firewall protection. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
NETWORK SEGMENTATION documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Installation and service identities, reviewed network membership/endpoint exposure descriptor revision, independently supplied observed connectivity/exposure references and host-control result. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Unapproved exposed endpoint observation is a distinct deviation; missing observed membership is Unknown. Do not infer permission or change topology from either. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-11: Synthetic service DB1 is declared restricted; observation reference associates it with public exposure, while host result is unknown. Report topology deviation and unresolved host evidence, not actual action. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
