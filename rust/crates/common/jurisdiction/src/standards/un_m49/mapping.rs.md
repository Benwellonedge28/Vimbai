## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: no part of Vimbai groups countries by UN region, and no copy of the list is held.

# Ownership

This file owns **mapping** for `jurisdiction/standards/un_m49`. Planned target `src/standards/un_m49/mapping.rs` appears in the [pinned design](../../../JURISDICTION-DESIGN.md) at source line 856; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Map codes using source authority and edition. Do not overwrite old identifiers or treat approximate cross-references as identical. Keep mapping candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

Numeric-looking external code stays a string preserving leading zeros and original register.

# Integration

```text
qualified territorial registers or legacy records
   ↓
mapping
   ↓
reference resolvers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid mapping inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Edition M1 contains literal 012; lookup with code 12 does not silently resolve 012.

Apply [J1](../../../ACCEPTANCE-148.md#j1) once implemented. Assert mapping behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
