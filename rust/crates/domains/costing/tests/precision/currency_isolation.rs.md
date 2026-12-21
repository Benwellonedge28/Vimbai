<!-- Currency Isolation evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned currency isolation verification for Costing `tests/precision`. Planned target `tests/precision/currency_isolation.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3789. The pinned owner design declares `tests/precision/currency_isolation.rs` at line 3789.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Select a versioned registered formula by method and supply typed inputs. Vimbai Cost Accounting owns pure algorithms; a domain wrapper cannot implement competing formulas or turn a legacy float into authoritative exact output. The currency isolation check reports the reason and affected scope, and leaves independently confirmed prior state intact.

# Integration

~~~text
current Costing request and approved calculation adapter
   ↓
Currency Isolation evidence boundary
   ↓
calculation result review
~~~

# Scalability

No semantic limit is imposed on legitimate currency isolation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`MethodUnavailable`, `UnsupportedPrecision`, `UnqualifiedOutput`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `MethodId`, `MethodEdition`, `InputEvidence`, `ExactInputs`, `Currency`, `Dimension`, `ResultKind`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** Run the same exact input through the registered owner and domain adapter; compare numeric values, units, and undefined-result status. A float-only legacy result may be displayed as tagged legacy evidence but is not promoted. At the currency isolation boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: The currency isolation check reports the reason and affected scope, and leaves independently confirmed prior state intact. Compare the independent source result, not an inferred write.
