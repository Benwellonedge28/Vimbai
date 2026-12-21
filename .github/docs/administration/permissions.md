# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the administrative view that correlates requested repository/environment/workflow purpose to separately observed authorization and review records, without creating a new authorization engine. Authority remains with Repository owner and actual provider authorization subsystem. Exact planned location `.github/docs/administration/permissions.md`; [pinned master](../../GITHUB-DESIGN.md#L2232) line 2232 and contextual lines 662–668, 1536–1573.

Proposed decision: Use least privilege, explicit purpose, scope and bounded validity; owner-confirmed role matrix is required for any actual grant. Separate repository membership, environment and workflow permissions; expired/missing grants remain unqualified. Explicit owner approval is required for the proposed normative policy and any actual provider or operational change.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [.github/governance/access/permission_boundaries.md](../../governance/access/permission_boundaries.md) — SHA-256 `43d926420f1a9b6af8301adb1bed528c457c4d2d6f2ab43330e936274bdbb213`
- [.github/governance/access/least_privilege.md](../../governance/access/least_privilege.md) — SHA-256 `394d4c95b16bd6323c0937ea6d37535da6869470667f6d5c055735a990f95f30`
- [.github/governance/access/access_review.md](../../governance/access/access_review.md) — SHA-256 `a5e7b214dbc7e91f67f80540d90b25286ac7101374d9f61ef2f7a7e452af148a`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

Repository membership is not authority on an environment, workflow, or privileged operation. Scope and expiry cannot be inferred from the actor or label. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
permissions documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Opaque actor and permission scope references, purpose, requested operation, permission observation, review and expiry references. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Unverified or expired permission is Unqualified; mismatched environment scope cannot approve the requested operation. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-02: Synthetic actor A has repository-only access and no environment approval reference. Review of proposed environment operation E remains unqualified; report missing evidence rather than imply authorization. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
