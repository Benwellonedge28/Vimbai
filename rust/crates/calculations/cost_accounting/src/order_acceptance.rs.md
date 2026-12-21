# Special order recommendation compatibility

Pinned source: [rust/crates/calculations/cost_accounting/src/order_acceptance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/order_acceptance.rs). Git blob `f151db1e0840fc9f46ff4a79d712fd5baca3dca2`.

**Observed at the pin.** Incremental fixed cost appears in minimum price but is excluded from recommendation contribution; displaced sales supply opportunity cost, one-time variant treats spare capacity distinctly.

**Implementation and preservation contract.** Preserve reason strings and differing basis while labelling results modeled, not approved spending or scheduling.

**Acceptance and floor.** Price6 variable5 units10 fixed20 can yield ACCEPT despite minimum7; equal opportunity and contribution is INDIFFERENT.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Order acceptance compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of order acceptance. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/order_acceptance.rs`, line 8. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Incremental fixed cost appears in minimum price but is excluded from recommendation contribution; displaced sales supply opportunity cost, one-time variant treats spare capacity distinctly. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Order acceptance compatibility and qualified results
   ↓
Scoped order acceptance compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Price6 variable5 units10 fixed20 can yield ACCEPT despite minimum7; equal opportunity and contribution is INDIFFERENT. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
