# Ownership

This file owns factor override for Environmental.

Exact repository placement verified against [pinned master](../../ENVIRONMENTAL-DESIGN.md) line 812 for `rust/crates/domains/environmental/src/emission_factors/factor_override.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own universal units, data custody, financial posting, regulatory decisions or independent audit conclusions.

# Invariants

Planned module, not implemented at the pin. ENVIRONMENTAL-DESIGN.md line 812 specifies src/emission_factors/factor_override.rs.

Required behavior: Store original factor, override evidence, reason and scope; block silent substitution.

Reconciliation rule: An override is a separate immutable reference linking the original factor revision, proposed replacement revision, reason and scoped evidence; equal priority does not erase the original.

# Integration

```text
authorised measurement, supplier or qualified methodology source
   ↓
factor override for Environmental
   ↓
qualified environmental inventory, Reporting or independent assurance consumer
```

# Scalability

No semantic limit is imposed on observation, obligation or evidence counts and retained revisions. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, effective and recorded cuts, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable measurement or obligation revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic factor records F1 and F2 share priority and scope but differ in source revision. The override proposal identifies F1 and F2 separately and remains unresolved without a qualified determination.

Case trace: EC69-03 (preserved original local case).

EC69-03 (NotRun): Two valid different factors have same priority for the same activity and geography. Expected: Block result pending resolution rather than picking an input from list order. Equivalent evidence may be preserved together.


---



### Revision 69: Factor Override

**Planned; NotRun.** `src/emission_factors/factor_override.rs` is absent from pin `2187ba166dcc`; see [ENVIRONMENTAL-DESIGN.md](../../ENVIRONMENTAL-DESIGN.md) (pinned blob `e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39`, line 812).

Store original factor, override evidence, reason and scope; block silent substitution.

Acceptance: EC69-03 (NotRun): Two valid different factors have same priority for the same activity and geography. Expected: Block result pending resolution rather than picking an input from list order. Equivalent evidence may be preserved together.
