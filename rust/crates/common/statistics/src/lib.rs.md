# Ownership

This file owns the lib contract for Statistics `src`. Planned Rust target `src/lib.rs`. The pinned [Statistics design](../STATISTICS-DESIGN.md) declares it at source line 410; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Compose safe reusable statistics without reading external data or creating domain effects. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

```text
Scoped statistical requests
   ↓
lib
   ↓
Pure Statistics interfaces
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate src data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by authorized dataset, effective cutoff and stable scoped observation key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded views and safe numeric/range checks; keep raw confidential data out of diagnostics.

# Errors

Use typed WrongScope / InvalidDomain / MissingObservation / PrecisionLoss outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `method_ref`, `dataset_ref`, `context_ref`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

Apply [D146-A](../STATISTICS-ACCEPTANCE-146.md#d146-a) (NotRun) at this module boundary. Vary one scope, cutoff or unit while keeping values equal and test refusal or limited coverage. Compare outcome, coverage and original input references.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/statistics/STATISTICS-DESIGN.md#L410) declares this planned module, not an active implementation. Extend [D146-A](../STATISTICS-ACCEPTANCE-146.md#d146-a) using isolated synthetic fixtures only.

Importing the facade performs no I/O. A declared exclusion on [1, Missing, 3, 5] retains original IDs and gives three eligible and one missing; wrong units are not combined.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
