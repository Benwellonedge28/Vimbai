<!-- Src Formulas interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `calculation_trace.rs`, `cycle_detection.rs`, `dependency_graph.rs`, `dimensional_analysis.rs`, `division_policy.rs`, `evaluation_context.rs`, `evaluation_result.rs`, `execution_budget.rs`, `expression.rs`, `expression_type.rs`, `expression_validation.rs`, `formula.rs`, `formula_definition.rs`, `function_reference.rs`, `missing_value_propagation.rs`, `precision_contract.rs`. The pinned owner design declares `src/formulas/mod.rs` at line 777.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use a closed typed expression plan; reject cycles and unsupported operations. Delegate mathematics to named calculation owners. No dynamically executed user code, implicit rounding or unsafe side effects. Expose these mapped children: `calculation_trace.rs`, `cycle_detection.rs`, `dependency_graph.rs`, `dimensional_analysis.rs`, `division_policy.rs`, `evaluation_context.rs`, `evaluation_result.rs`, `execution_budget.rs`, `expression.rs`, `expression_type.rs`, `expression_validation.rs`, `formula.rs`, `formula_definition.rs`, `function_reference.rs`, `missing_value_propagation.rs`, `precision_contract.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `calculation_trace.rs`, `cycle_detection.rs`, `dependency_graph.rs`, `dimensional_analysis.rs`, `division_policy.rs`, `evaluation_context.rs`, `evaluation_result.rs`, `execution_budget.rs`, `expression.rs`, `expression_type.rs`, `expression_validation.rs`, `formula.rs`, `formula_definition.rs`, `function_reference.rs`, `missing_value_propagation.rs`, `precision_contract.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved typed analytical expressions and registered owner operations
   ↓
Src Formulas interface composition
   ↓
validated calculation adapters
~~~

# Scalability

No semantic limit is imposed on eligible formulas module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `CycleDetected`, `UnsupportedOperation`, `UnitMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `FormulaId`, `MethodEdition`, `InputMeasureRefs`, `TargetUnit`, `PlanRevision`, `TraceRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Reject dependency cycle A→B→A before evaluation. A valid plan cannot add an amount to a duration or silently publish a float as an exact amount. For this module, compare closure over `calculation_trace.rs`, `cycle_detection.rs`, `dependency_graph.rs`, `dimensional_analysis.rs`, `division_policy.rs`, `evaluation_context.rs`, `evaluation_result.rs`, `execution_budget.rs`, `expression.rs`, `expression_type.rs`, `expression_validation.rs`, `formula.rs`, `formula_definition.rs`, `function_reference.rs`, `missing_value_propagation.rs`, `precision_contract.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
