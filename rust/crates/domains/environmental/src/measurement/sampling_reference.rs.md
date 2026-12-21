# Ownership

This file owns sampling reference for Environmental.

Exact planned placement: [pinned master](../../ENVIRONMENTAL-DESIGN.md) at source line 593; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own universal units, data custody, financial posting, regulatory decisions or independent audit conclusions.

# Invariants

Planned module, not implemented at the pin. ENVIRONMENTAL-DESIGN.md line 593 specifies src/measurement/sampling_reference.rs.

Required behavior: Bind population, method and sample chain without asserting independent assurance from selection.

Reconciliation rule: A supplied sampling-document descriptor retains its original ID and revision as opaque administrative metadata, not a sampling procedure or environmental inference.

# Integration

```text
authorised measurement, supplier or qualified methodology source
   ↓
sampling reference for Environmental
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

Historical case `EC69-08` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1517; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock environmental archive has sampling-document reference S1 revision 2 but no observation result; read S1 and missing result.

EC69-08 (NotRun): Unverified observation, internal review, and external independent conclusion are ingested independently. Expected: Only explicit owner-authorized independent conclusion is displayed as assurance, limited to its own scope.


---



### Revision 69: Sampling Reference

**Planned; NotRun.** `src/measurement/sampling_reference.rs` is absent from pin `2187ba166dcc`; see [ENVIRONMENTAL-DESIGN.md](../../ENVIRONMENTAL-DESIGN.md) (pinned blob `e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39`, line 593).

Bind population, method and sample chain without asserting independent assurance from selection.

Acceptance: EC69-08 (NotRun): Unverified observation, internal review, and external independent conclusion are ingested independently. Expected: Only explicit owner-authorized independent conclusion is displayed as assurance, limited to its own scope.
