# Ownership

This file owns crate-level evidence for exact monetary and allocation conformance across Costing and pure calculation owner. The exact design location `rust/crates/domains/costing/CONFORMANCE.md` is listed in `rust/crates/domains/costing/COSTING-DESIGN.md` line 297. Costing owns cost-object references, accumulation and allocation candidates; pure formulas belong to the approved calculations component, exact Money to Common, financial recognition to Accounting and authoritative financial commitments to Ledger Core through Ledger Services. No source behavior or active module layout changes.

# Does not own

This file does not execute actions, implement protected authority, initiate financial commitments or assert real operational outcomes. It does not change existing source, active configuration, or owner contracts.

# Invariants

- Synthetic USD1 allocation to three equal recipients produces rounded components. Required outcome: Total plus tracked residual remains USD1; no financial posting or executed conformance claim.
- Keep scoped source identities, documentary revisions, independent evidence and unknown status distinct; a descriptive reference is not permission, execution or commitment proof.
- No document status may fabricate an external outcome or strengthen an unavailable qualification.

# Integration

```text
administrative record references from authoritative owner
    ↓
domains/costing/CONFORMANCE.md
    ↓
documentary provenance or verification consumer
```

Only existing qualified owner-provided references are consumed. This interface describes evidence and does not dispatch or perform the underlying action.

# Scalability

No semantic limit is imposed on the number of legitimate documentary references for crate-level evidence for exact monetary and allocation conformance across Costing and pure calculation owner. Use scoped bounded record pages and explicit incomplete state on exhaustion; do not silently drop unresolved evidence.

# Determinism

For identical original record identities, source revisions, scoped context and evidence status, documentary interpretation remains the same. Labels, transport ordering or newer source editions cannot retroactively alter historical meaning.

# Resource safety

Use safe Rust and bounded synthetic fixture input. No real execution, credentials, confidential parameter contents, protected material, live financial operation or external access is required. Do not expose private payloads or invent completed outcomes.

# Errors

Missing receipt, unsupported reference edition, contradictory source revision, unknown outcome and resource exhaustion remain distinct. Do not interpret an indeterminate result as a completed action or authority decision.

# Serialization

Preserve opaque source identity, recorded scope, operation reference, revision, applicable receipt kind and explicit unknown/disputed status. Use existing approved typed formats; canonical Common Money and quantities where applicable. No sensitive parameter values or execution instructions are serialized in this contract.

# Testing

Proposed EXT140-5158 (NotRun). Fixture: Synthetic USD1 allocation to three equal recipients produces rounded components. Expected: Total plus tracked residual remains USD1; no financial posting or executed conformance claim. Verify exact scoped documentary relationships and result state rather than counting labels or simulating protected operations. No live action or runtime acceptance is claimed.
