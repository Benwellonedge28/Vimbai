# Ownership

This file owns mobile combustion for Environmental.

Exact repository placement verified against [pinned master](../../../ENVIRONMENTAL-DESIGN.md) line 686 for `rust/crates/domains/environmental/src/emissions/scope_1/mobile_combustion.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own universal units, data custody, financial posting, regulatory decisions or independent audit conclusions.

# Invariants

Planned module, not implemented at the pin. ENVIRONMENTAL-DESIGN.md line 686 specifies src/emissions/scope_1/mobile_combustion.rs.

Required behavior: Retain mobile-source provenance and boundary; avoid duplicate allocation with transport claims in same inventory.

Reconciliation rule: An emission inventory observation preserves its original activity identity and inventory boundary; duplicate evidence for that identity must not create another contribution.

# Integration

```text
authorised measurement, supplier or qualified methodology source
   ↓
mobile combustion for Environmental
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

File-specific proposed acceptance (NotRun): Two fictional inventory rows both reference observation M1 in inventory I1; I1 has one contribution after qualified equivalence, while the separate inventory I2 remains independent.

Case trace: EC69-05 (preserved original local case).

EC69-05 (NotRun): Same supplier activity appears in two datasets within one inventory. Expected: Deduplicate qualified equivalents or hold ambiguity for review; other entities retain independent inventories.


---



### Revision 69: Mobile Combustion

**Planned; NotRun.** `src/emissions/scope_1/mobile_combustion.rs` is absent from pin `2187ba166dcc`; see [ENVIRONMENTAL-DESIGN.md](../../../ENVIRONMENTAL-DESIGN.md) (pinned blob `e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39`, line 686).

Retain mobile-source provenance and boundary; avoid duplicate allocation with transport claims in same inventory.

Acceptance: EC69-05 (NotRun): Same supplier activity appears in two datasets within one inventory. Expected: Deduplicate qualified equivalents or hold ambiguity for review; other entities retain independent inventories.
