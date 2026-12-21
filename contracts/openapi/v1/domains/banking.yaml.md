# Ownership

This file owns the generated route coverage contract for Vimbai banking, version 1.0.0. Exact source [contracts/openapi/v1/domains/banking.yaml](banking.yaml) at commit ad1ab92eba34d692aa4ab992876ee5d7a72c7b52, SHA-256 d74ef77d193eaa7230f0a577b584c911cf943e28f5889abaecfe8619b314feac.
Owning design: [contracts/CONTRACTS-DESIGN.md](../../../CONTRACTS-DESIGN.md).

# Does not own

It does not own runtime routing, handler execution, authority, credential handling, domain calculations, ledger effects or deployment. The engine and authoritative owner interfaces retain these duties.

# Invariants

The pinned file has 101 path templates, 125 methods and 1 named component schemas. Anchor getBankAccountBalance (GET /bank-account-balance/{}); declared response keys: 200, 401, 403, 404, 422. Source has 15 repeated operation labels; retain exact method/path identity and report ambiguity. Generated engine route inventory: unspecified success schema is intentionally unspecified; owner HTTP fixtures supply actual wire evidence. A declared address is not a handler execution or effect.

# Integration

```text
Pinned engine route declarations
   ↓
OpenAPI banking metadata contract
   ↓
Read-only route coverage and compatibility consumers
```

# Scalability

No semantic limit is imposed on scoped legitimate descriptor records. Process bounded pages within configured review budgets; return explicit incomplete evidence rather than silently dropping records.

# Determinism

Freeze OpenAPI edition, source digest, exact method/path/operationId tuples including getBankAccountBalance (GET /bank-account-balance/{}); compare reference targets and response keys deterministically, without merging labels across scopes.

# Resource safety

Use safe Rust owner tooling, checked sizes and bounded metadata inspection, only inert synthetic inputs. Never contact a listed address, operate a service, process live credentials or change business records. Preserve redacted diagnostic metadata.

# Errors

Report invalid YAML, missing operation label, unresolved local reference, compatibility change and incomplete coverage. Do not qualify unknown schemas or results.

# Serialization

Retain OpenAPI 3.1.0, info.version, actual method/path/operationId and declared parameters, response codes and component refs. Distinguish unspecified shape from verified response schema; no invented fields.

# Testing

**Proposed; NotRun.** Remove exact method/path for getBankAccountBalance from a synthetic metadata copy; require a missing pair finding, no replacement route inferred. Keep declared response keys 200, 401, 403, 404, 422, with unspecified success shape still unspecified. No service invocation, deployment or financial effect.
