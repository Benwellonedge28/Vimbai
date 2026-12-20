<!-- Src Actuarial Integration Obligations composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src actuarial integration obligations module surface and declared child composition, including `catastrophe_loss_reference.rs`, `expected_cash_flow_reference.rs`, `uncertain_obligation_reference.rs`. The pinned owner design declares `src/actuarial_integration/obligations/mod.rs` at line 2002.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Delegate pure calculations. Require method, input evidence and domain applicability; preserve owner-qualified assumptions and uncertainty. A legacy scalar or signal cannot grant claims, pension funding, regulatory clearance or risk approval. Expose these mapped children: `catastrophe_loss_reference.rs`, `expected_cash_flow_reference.rs`, `long_term_exposure.rs`, `uncertain_obligation_reference.rs`. Module import does not execute work. Keep the previously verified interfaces `catastrophe_loss_reference.rs`, `expected_cash_flow_reference.rs`, `uncertain_obligation_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
registered calculation, Statistics, Actuarial and Risk owners
   ↓
Src Actuarial Integration Obligations composition boundary
   ↓
qualified methodological output and interpretation
~~~

# Scalability

No semantic limit is imposed on eligible actuarial integration / obligations module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MethodUnsupported`, `UnqualifiedInputs`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OwnerRef`, `MethodEdition`, `PopulationSnapshot`, `AssumptionVersion`, `Currency`, `Uncertainty`, `ConfidenceStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A pension analysis receives an expected return and an observed return of exactly zero. Keep the observed zero; missing actual stays Missing rather than substituting expected return. Exercise the composition with the verified neighboring interfaces `catastrophe_loss_reference.rs`, `expected_cash_flow_reference.rs`, `uncertain_obligation_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
