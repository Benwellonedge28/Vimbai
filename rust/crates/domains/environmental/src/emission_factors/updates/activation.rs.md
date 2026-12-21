# Ownership

This file owns activation for Environmental.

Exact repository placement verified against pinned master line 833; planned design only, not implementation evidence.

# Does not own

This file does not own universal units, data custody, financial posting, regulatory decisions or independent audit conclusions.

# Invariants

Planned module, not implemented at the pin. ENVIRONMENTAL-DESIGN.md line 833 specifies src/emission_factors/updates/activation.rs.

Required behavior: Activate approved dataset version for eligible future requests; old references and receipts remain usable.

Reconciliation rule: Carry externally reviewed dataset edition and effective/recorded intervals as metadata. The accepted historical report retains its exact original dataset reference; any correction is a separate report edition, not an overwrite or physical action.

# Integration

```text
authorised measurement, supplier or qualified methodology source
   ↓
activation for Environmental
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

File-specific proposed acceptance (NotRun): A synthetic building electricity factor description version 1 was used by report R1; version 2 is received later and claims an earlier effective date. Preserve R1 and original input references; R2 must be distinct and no actual environmental operation occurs.

EC69-02 (NotRun): A factor is corrected in March for an activity observed in January, after original report issue. Expected: Original report remains reproducible; restatement references new version and both recorded and effective dates.


---



### Revision 69: Activation

**Planned; NotRun.** `src/emission_factors/updates/activation.rs` is absent from pin `2187ba166dcc`; see [ENVIRONMENTAL-DESIGN.md](../../../ENVIRONMENTAL-DESIGN.md) (pinned blob `e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39`, line 833).

Activate approved dataset version for eligible future requests; old references and receipts remain usable.

Acceptance: EC69-02 (NotRun): A factor is corrected in March for an activity observed in January, after original report issue. Expected: Original report remains reproducible; restatement references new version and both recorded and effective dates.
