<!-- Units contextual definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **contextual definition** for `units/systems/traditional`. Planned target `src/systems/traditional/contextual_definition.rs` appears in the pinned design at source line 499; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

An editioned traditional unit may require region, commodity or historic context; absent context yields candidates, not a guessed magnitude. Carry contextual definition as a typed element of the systems / traditional boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Units contextual definition contract
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid contextual definition inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Alias and edition (NotRun).** Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. Verify the contextual definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
