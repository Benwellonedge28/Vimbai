## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: forms of government and constitutions are not needed by any part of Vimbai. Positions on places are in `recognition/`.

# Ownership

This file owns **political entity** for `jurisdiction/political`. Planned target `src/political/political_entity.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 538; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Record the declared geography, country or territorial relationship from the source perspective; containment, recognition and sovereignty are separate assertions. Carry political entity as a typed element of the political boundary; distinguish absent data, explicit values and failed qualification.

Political entity internal identity is separate from external identifier and retains its issuing register.

# Integration

```text
qualified territorial registers or legacy records
   ↓
political entity
   ↓
reference resolvers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid political entity inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Code 012 appears in A and B for distinct entities; qualified A lookup returns original text 012 and A identity only.

Apply [J1](../../ACCEPTANCE-148.md#j1) once implemented. Assert political entity behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
