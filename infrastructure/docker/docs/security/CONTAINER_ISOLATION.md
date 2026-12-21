# Ownership

**Proposed documentary resolution; actual implementation and acceptance NotRun.** This file owns the isolation-layer observation and qualification projection separating process/container execution boundary from installation/host, user/Book/organisation and federation boundaries. Authority remains with Docker image owner, actual container runtime/host owner, canonical Security and Tenancy. Exact planned location `infrastructure/docker/docs/security/CONTAINER_ISOLATION.md`; [pinned master](../../DOCKER-DESIGN.md#L2529) line 2529 and contextual lines 1208–1242.

Proposed decision: Require scoped runtime evidence for claimed container isolation; distinguish shared-kernel and independent host boundaries. Never represent container isolation as application tenancy, Book permission, independent-host isolation or federation authorization. This technical design projection derives from the already documented master constraints; no new owner-policy choice is asserted. Actual deployment decisions and evidence still require their authoritative owner.

This is a distinct owner-local document, linking rather than replacing these source contracts:

- [infrastructure/docker/contracts/CONTAINER-ISOLATION-CONTRACT.md](../../contracts/CONTAINER-ISOLATION-CONTRACT.md) — SHA-256 `d317178f79d5033a436ad201679451ec1bf0fe75be0daaba55fa47fd1042646e`
- [infrastructure/compose/contracts/INSTALLATION-ISOLATION-CONTRACT.md](../../../compose/contracts/INSTALLATION-ISOLATION-CONTRACT.md) — SHA-256 `f4b4fb8727b81747544ab6538d9512a7950b3541eb40c3be3c3eb73ddb5e4bf7`
- [infrastructure/docker/tests/security/prohibited-privileges.md](../../tests/security/prohibited-privileges.md) — SHA-256 `e73c6b53d8866bc3d5e3503908e69d0ee62442a44ac186947ca119311fce0287`

# Does not own

This file does not own the actual mechanisms, provider state, protected credentials, actual authorization, operation execution, permission issuance, legal determinations or another component's domain semantics. The named owners report independent results. No active settings or source code are changed here.

# Invariants

A Pass for one boundary layer never implies another. The same image digest can execute under different isolation profiles. Preserve the original subject, scope, version and observation identity; separate proposal, approved policy (where applicable), reported result and independently qualified result. A missing observation cannot become success by omission or retry.

# Integration

```text
authoritative owner descriptor and independently scoped observation
    ↓
CONTAINER ISOLATION documentary projection
    ↓
qualified review record or explicit unknown/mismatch disposition
```

Logical input: Runtime/container profile identity, image digest, host and installation reference, boundary layer, independent assessment result and contextual application-owner references. Output: exact subject/scope, compared revisions and per-reference completeness/result disposition, preserving source ownership and historical observations. The emitted record cannot authorize an operation.

# Scalability

No semantic limit is imposed on legitimate in-scope review records. Use explicit bounded review budgets and stable page continuation, with semantically meaningful unknown or partial results. Partial coverage does not qualify the entire profile.

# Determinism

Pin source identity, exact subject scope, policy/contract edition, approved comparison profile and externally supplied observation cut. Compare by stable scoped identity and preserve distinct historical results. A changed input or rule edition requires requalification.

# Resource safety

Use Safe Rust where eventual implementation is applicable, scoped metadata only and synthetic test fixtures. Preserve private data at its authoritative boundary; do not copy usable credentials, access tokens or private evidence. Release bounded review resources on cancellation, and do not mutate a provider, repository, runtime or external state.

# Errors

Missing boundary evidence, layer mismatch or host/profile drift leaves the affected claim unqualified; no isolation guarantee inferred from metadata. Never collapse unsupported, missing, mismatched, incomplete, failed or observed Pass into one label. Retain affected reference identities without exposing private material.

# Serialization

Use versioned typed owner/subject references and input edition, observation/result reference and explicit qualification state. Preserve missing versus unknown versus explicit negative result, with provenance and exact scope. Never serialize raw secrets or actual protected operation payloads.

# Testing

**Proposed; NotRun.** INFRA146-13: Synthetic container C1 isolation result Pass is supplied; Book-scope isolation result NotRun. Container status may be recorded, Book isolation remains NotRun. Check that repeated comparison of the same complete synthetic input preserves original identity and disposition; no active settings, actual provider action or security mechanism is executed. Runtime/operational qualification remains separate.
