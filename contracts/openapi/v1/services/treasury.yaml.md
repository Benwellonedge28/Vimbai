# Ownership

This file owns the handwritten service wire contract for Vimbai cash optimisation, version 1.0.0. Exact source [contracts/openapi/v1/services/treasury.yaml](treasury.yaml) at commit ad1ab92eba34d692aa4ab992876ee5d7a72c7b52, SHA-256 2263a25ed7de8ced74624a8ae7d144a1378b84a0953d43b09c54ff3671b71768.
Owning design: [contracts/CONTRACTS-DESIGN.md](../../../CONTRACTS-DESIGN.md).

# Does not own

It does not own runtime routing, handler execution, authority, credential handling, domain calculations, ledger effects or deployment. The engine and authoritative owner interfaces retain these duties.

# Invariants

The pinned file has 4 path templates, 4 methods and 9 named component schemas. Anchor listCashAccounts (GET /cash-optimization/accounts/{company_id}); declared response keys: 200, 400. Handwritten service schema component CashAccountRequest, field company_id, required declarations company_id, account_name, account_type, balance. Preserve detailed wire shape independently of generated domain address inventory, not financial computation or commitment.

Pinned service contract describes replacement semantics for the stored suggestion set, not accumulating old runs. Interest rate is a decimal string in wire representation; a suggestion record is not cash transfer, settlement or financial commitment.

# Integration

```text
Pinned owner service schemas
   ↓
OpenAPI treasury metadata contract
   ↓
Read-only route coverage and compatibility consumers
```

# Scalability

No semantic limit is imposed on scoped legitimate descriptor records. Process bounded pages within configured review budgets; return explicit incomplete evidence rather than silently dropping records.

# Determinism

Freeze OpenAPI edition, source digest, exact method/path/operationId tuples including listCashAccounts (GET /cash-optimization/accounts/{company_id}); compare reference targets and response keys deterministically, without merging labels across scopes.

# Resource safety

Use safe Rust owner tooling, checked sizes and bounded metadata inspection, only inert synthetic inputs. Never contact a listed address, operate a service, process live credentials or change business records. Preserve redacted diagnostic metadata.

# Errors

Report invalid YAML, missing operation label, unresolved local reference, compatibility change and incomplete coverage. Do not qualify unknown schemas or results.

# Serialization

Retain OpenAPI 3.1.0, info.version, actual method/path/operationId and declared parameters, response codes and component refs. Distinguish unspecified shape from verified response schema; no invented fields.

# Testing

**Proposed; NotRun.** Compare isolated schema metadata at listCashAccounts (GET /cash-optimization/accounts/{company_id}) and component CashAccountRequest; remove required declaration for company_id in a synthetic revision. Report drift requiring owner compatibility review, not unchanged schema. Synthetic two suggestion-set revisions S1 and S2 for same company preserve supersession, not union; a decimal-string interest descriptor stays distinct from a JSON numeric lookalike. No cash movement. No service invocation, deployment or financial effect.
