# Ownership

This file owns the handwritten service wire contract for Vimbai overhead absorption, version 1.0.0. Exact source [contracts/openapi/v1/services/costing.yaml](costing.yaml) at commit ad1ab92eba34d692aa4ab992876ee5d7a72c7b52, SHA-256 fe29062f42cf50f071b46d1613bc54947b52eeece9060c7863a3401fd115cbe8.
Owning design: [contracts/CONTRACTS-DESIGN.md](../../../CONTRACTS-DESIGN.md).

# Does not own

It does not own runtime routing, handler execution, authority, credential handling, domain calculations, ledger effects or deployment. The engine and authoritative owner interfaces retain these duties.

# Invariants

The pinned file has 11 path templates, 11 methods and 18 named component schemas. Anchor listAbsorptionRates (GET /overhead-absorption-rate/rates); declared response keys: 200, 400. Handwritten service schema component AbsorptionRateRequest, field cost_centre_name, required declarations cost_centre_name, cost_centre_id, budgeted_overhead, budgeted_base_units. Preserve detailed wire shape independently of generated domain address inventory, not financial computation or commitment.

Pinned handwritten absorption contract distinguishes exact six-decimal-scale money strings from JSON numbers. Preserve wire compatibility without imposing that scale on the authoritative Common numeric model. All declared Book-scoped amounts retain source identity.

# Integration

```text
Pinned owner service schemas
   ↓
OpenAPI costing metadata contract
   ↓
Read-only route coverage and compatibility consumers
```

# Scalability

No semantic limit is imposed on scoped legitimate descriptor records. Process bounded pages within configured review budgets; return explicit incomplete evidence rather than silently dropping records.

# Determinism

Freeze OpenAPI edition, source digest, exact method/path/operationId tuples including listAbsorptionRates (GET /overhead-absorption-rate/rates); compare reference targets and response keys deterministically, without merging labels across scopes.

# Resource safety

Use safe Rust owner tooling, checked sizes and bounded metadata inspection, only inert synthetic inputs. Never contact a listed address, operate a service, process live credentials or change business records. Preserve redacted diagnostic metadata.

# Errors

Report invalid YAML, missing operation label, unresolved local reference, compatibility change and incomplete coverage. Do not qualify unknown schemas or results.

# Serialization

Retain OpenAPI 3.1.0, info.version, actual method/path/operationId and declared parameters, response codes and component refs. Distinguish unspecified shape from verified response schema; no invented fields.

# Testing

**Proposed; NotRun.** Compare isolated schema metadata at listAbsorptionRates (GET /overhead-absorption-rate/rates) and component AbsorptionRateRequest; remove required declaration for cost_centre_name in a synthetic revision. Report drift requiring owner compatibility review, not unchanged schema. Synthetic amount represented as a decimal string remains exact; the otherwise numerically equal JSON numeric representation is incompatible for a money field. An absent Book reference is not a qualified record. No service invocation, deployment or financial effect.
