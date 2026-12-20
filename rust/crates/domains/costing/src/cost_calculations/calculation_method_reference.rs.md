<!-- Costing calculation method reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation method reference contract for Costing `cost_calculations`. Planned target `src/cost_calculations/calculation_method_reference.rs` appears in the pinned master at source line 1851.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Select a versioned registered formula by method and supply typed inputs. Vimbai Cost Accounting owns pure algorithms; a domain wrapper cannot implement competing formulas or turn a legacy float into authoritative exact output. Calculation method reference binds the authoritative owner, stable source ID and exact revision. Keep unqualified, provisional and durable evidence distinct.

# Integration

~~~text
current Costing request and approved calculation adapter
   ↓
Costing calculation method reference contract
   ↓
calculation result review
~~~

# Scalability

No semantic limit is imposed on legitimate calculation method reference inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MethodUnavailable`, `UnsupportedPrecision`, `UnqualifiedOutput`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `MethodId`, `MethodEdition`, `InputEvidence`, `ExactInputs`, `Currency`, `Dimension`, `ResultKind`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Run the same exact input through the registered owner and domain adapter; compare numeric values, units, and undefined-result status. A float-only legacy result may be displayed as tagged legacy evidence but is not promoted. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for calculation method reference from another Book or owner revision. The current calculation method reference evidence must not qualify, even with equal values; neither record is rewritten.
