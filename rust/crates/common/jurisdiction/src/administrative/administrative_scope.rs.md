## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. No subdivision is listed: no source of official subdivision data is chosen (see the register of open questions). A business that needs one can keep its own with `custom/registration.rs`.

<!-- Jurisdiction administrative scope contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **administrative scope** for `jurisdiction/administrative`. Planned target `src/administrative/administrative_scope.rs` appears in the pinned design at source line 531; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Record the declared geography, country or territorial relationship from the source perspective; containment, recognition and sovereignty are separate assertions. Carry administrative scope as a typed element of the administrative boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Jurisdiction administrative scope contract
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid administrative scope inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Qualified identities (NotRun).** Two fixture registers assign code 012 to different territories. Unqualified lookup is Ambiguous; register A and edition S1 select A, with leading zero intact. Verify the administrative scope result tracks its own scoped evidence; an unavailable owner result stays unresolved.
