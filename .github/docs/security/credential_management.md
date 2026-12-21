# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the a credential-purpose inventory and review projection joining opaque credential class/owner references with required scope, validity and independently supplied lifecycle status. Authority remains with Repository owner and approved credential provider; canonical Security scope. Exact planned location `.github/docs/security/credential_management.md`; [pinned master](../../GITHUB-DESIGN.md#L2251) line 2251 and contextual lines 1536–1573.

Proposed decision: Credential values never belong in Git or documents. Require purpose-specific scope, approved provider authority, expiry/revocation evidence, and non-secret lifecycle inventory; prefer supported bounded credentials rather than standing broad grants. Actual lifecycle procedures require owner and provider qualification. Explicit owner approval is required for the proposed normative policy and any actual provider or operational change.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [.github/governance/access/least_privilege.md](../../governance/access/least_privilege.md) — SHA-256 `394d4c95b16bd6323c0937ea6d37535da6869470667f6d5c055735a990f95f30`
- [.github/agents/permissions/temporary_authorisation.md](../../agents/permissions/temporary_authorisation.md) — SHA-256 `c9eec956b7f0a1363e3d9a4b86f0cf1b458878f54354dd442f1445b7586b91e9`
- [.github/agents/permissions/revocation.md](../../agents/permissions/revocation.md) — SHA-256 `a83feda71169249a47a052bed6dd6037687bc4ef445b5416ccdaa8279e9be15a`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

A recorded credential ID is not proof of validity, possession or permission; missing validity or scope evidence prevents qualification. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
credential management documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Opaque credential reference, category, purpose, owner, allowed operation scope, lifecycle edition, approval and expiry/revocation status references. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Treat expired/revoked/unknown status separately, redact protected details, and do not synthesize an available credential. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-05: Synthetic credential C1 is inventoried for staging only, while requested scope is production. Return ScopeMismatch and no usable credential material. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
