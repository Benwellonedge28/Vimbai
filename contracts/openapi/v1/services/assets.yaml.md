# Ownership

This file owns the handwritten service wire contract for Vimbai fixed assets register, version 1.0.0. Exact source [contracts/openapi/v1/services/assets.yaml](assets.yaml) at commit ad1ab92eba34d692aa4ab992876ee5d7a72c7b52, SHA-256 a914f0ac19dcca85a23b0695f411e76e0a532c00dc8d7f35ab1a958bd644b9aa.
Owning design: [contracts/CONTRACTS-DESIGN.md](../../../CONTRACTS-DESIGN.md).

# Does not own

It does not own runtime routing, handler execution, authority, credential handling, domain calculations, ledger effects or deployment. The engine and authoritative owner interfaces retain these duties.

# Invariants

The pinned file has 6 path templates, 7 methods and 7 named component schemas. Anchor listFixedAssets (GET /fixed-assets-register/assets); declared response keys: 200. Handwritten service schema component AssetRequest, field asset_code, required declarations asset_code, asset_name, category, acquisition_date, acquisition_cost, useful_life_years. Preserve detailed wire shape independently of generated domain address inventory, not financial computation or commitment.

Pinned register describes shared FixedAsset records, starting net book value equal to acquisition cost, and legacy disposed label at salvage. Keep physical disposal evidence separate from that legacy valuation label; do not convert current compatibility behavior into disposal authority.

# Integration

```text
Pinned owner service schemas
   ↓
OpenAPI assets metadata contract
   ↓
Read-only route coverage and compatibility consumers
```

# Scalability

No semantic limit is imposed on scoped legitimate descriptor records. Process bounded pages within configured review budgets; return explicit incomplete evidence rather than silently dropping records.

# Determinism

Freeze OpenAPI edition, source digest, exact method/path/operationId tuples including listFixedAssets (GET /fixed-assets-register/assets); compare reference targets and response keys deterministically, without merging labels across scopes.

# Resource safety

Use safe Rust owner tooling, checked sizes and bounded metadata inspection, only inert synthetic inputs. Never contact a listed address, operate a service, process live credentials or change business records. Preserve redacted diagnostic metadata.

# Errors

Report invalid YAML, missing operation label, unresolved local reference, compatibility change and incomplete coverage. Do not qualify unknown schemas or results.

# Serialization

Retain OpenAPI 3.1.0, info.version, actual method/path/operationId and declared parameters, response codes and component refs. Distinguish unspecified shape from verified response schema; no invented fields.

# Testing

**Proposed; NotRun.** Compare isolated schema metadata at listFixedAssets (GET /fixed-assets-register/assets) and component AssetRequest; remove required declaration for asset_code in a synthetic revision. Report drift requiring owner compatibility review, not unchanged schema. Frozen asset descriptor cost 100 and salvage 20 starts with book value 100; a legacy salvage-level disposed label without retirement evidence is not a confirmed physical disposal. No service invocation, deployment or financial effect.
