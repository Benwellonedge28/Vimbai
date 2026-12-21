# Ownership

This file owns the random source contract for Statistics `randomness`. Planned Rust target `src/randomness/random_source.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1079; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Separate seed data and generator semantics; never use authentication secrets. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

A source used for reproducible synthetic forecast evaluation declares its nonsecurity scope, edition and draw cursor; oversupply cannot silently alter the consumer cursor.

# Integration

```text
Approved numeric simulation seed inputs
   ↓
random source
   ↓
Reproducible nonsecurity statistical streams
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate randomness data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `algorithm_ref`, `seed_ref`, `stream_id`, `position`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Use scripted fixture source [0.25,0.75] for two demand draws. Replay with cursor zero repeats the order, and a third request from that bounded fixture explicitly returns exhaustion.

Shared acceptance context: Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
