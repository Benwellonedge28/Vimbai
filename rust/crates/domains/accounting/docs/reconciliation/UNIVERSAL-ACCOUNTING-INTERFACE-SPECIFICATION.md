# Universal accounting interface specification
Status: logical design candidate, not verified Rust signatures. Reuse existing contracts before materialising types.

| Operation | Explicit input | Output |
|---|---|---|
| Evaluate | canonical economic event reference, Book scope, policy revision, evidence, effective and knowledge times | recognition decision, reasons, missing evidence |
| Prepare | evaluated decision, authoritative measurements, expected revision | balanced posting intention or typed failure |
| Submit | intention, trusted execution context, stable operation identity | established execution-path outcome, including unknown |
| Resolve | operation identity and authorised scope | authoritative receipt or unresolved outcome |
| Query | scope, accounting basis, snapshot, dimensions, cursor | statement semantics, provenance, completeness and continuation |
| Simulate | explicit hypothetical inputs and policy version | noncommitted scenario result |
| Correct | original decision and receipt references, correction evidence | new correction intention; never mutation of history |

No caller-specific dispatch, fixed domain enumeration, new Money/event schema, permission engine, ledger commit engine or mathematical library. Distinguish invalid, unsupported, indeterminate, denied, conflict, provisional and committed results. Authorisation is evaluated externally and bound to scope and revision. Unknown commit must be resolved with the same identity. Batch and streaming preserve individual outcomes and bounded backpressure via Runtime. Queries do not require period closure. Extensions are versioned accounting treatments selected by economic substance, not caller identity.

Acceptance: unrelated authorised consumers obtain identical decisions for equivalent inputs; unknown future event returns explicit unsupported or review; cross-Book access denied; repeat requests preserve identity; simulations cannot post; incomplete snapshots disclosed; historical policy replay reproducible. Existing public APIs remain until migration and parity tests pass. Exact upstream types and transport bindings remain open.
