<!-- Country scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **country** for `jurisdiction/countries`. Planned target `src/countries/country.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 502; no existing source is replaced. The pinned owner design declares `src/countries/country.rs` at line 502.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Record the declared geography, country or territorial relationship from the source perspective; containment, recognition and sovereignty are separate assertions. Carry country as a typed element of the countries boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Country scoped evidence
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid country inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Two catalogue snapshots record a stable territory identifier with different display labels and source editions. Use cut-specific label while retaining exact identity; absent source does not imply country status.
