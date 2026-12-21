# Ownership

This file owns the XBRL-family report-representation descriptor and supplied taxonomy-edition reference. The [pinned master](../../../../INTEGRATIONS-DESIGN.md) explicitly declares `src/standards/reporting/xbrl/` at line 919; [immutable owner pin](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L919). Under the approved design-only scope, this necessary module-entry contract gives the declared directory a precise bounded responsibility. It is not an already named Rust source file, implemented capability or addition of speculative descendants.

# Does not own

This file does not own a parser, external service, transport, submission, authentication, actual schema or standards validation, legal or accounting meaning, or authoritative business state. The originating owner retains the source artifact, canonical schema and separately supplied review evidence.

# Invariants

Retain original report reference, declared representation edition and opaque taxonomy reference separately from supplied review and authoritative reporting calculations. A taxonomy label is not evidence of completeness, approved report edition, or factual correctness.

Master lines 934–958 assign exchange-format binding and interoperability-profile scope, not duplicate financial meaning. Conformance metadata is a reference to separately qualified evidence; a declared edition, catalogue entry, or successful metadata review does not establish conformance or advertise support.

# Integration

```text
Frozen original reference + supplied family representation evidence
   ↓
xbrl descriptor entry
   ↓
Read-only interoperability profile and reconciliation catalogue
```

# Scalability

No semantic limit is imposed on legitimate scoped representation descriptors. Page catalogue reviews within configured data and memory budgets; return an explicit incomplete result and preserve source references, never infer missing evidence from partial coverage.

# Determinism

Pin report identity, taxonomy edition label and review pointer; a change in taxonomy edition retains its own representation evidence. Do not use the current clock, external authorities or defaults to replace a historical edition.

# Resource safety

Use safe Rust, checked lengths and immutable scoped references. Retain minimal inert metadata only; enforce configured review budgets and cooperative cancellation. No live payload inspection, request, external network, parser or domain mutation.

# Errors

ReportReferenceUnknown, TaxonomyEditionMismatch, ReviewUnqualified, RepresentationConflict, BudgetExceeded. Preserve unknown, invalid and conflicting source evidence separately; unsupported representation remains unresolved rather than taking a substitute family.

# Serialization

Version report reference, declared representation edition, taxonomy reference and edition, plus original source scope, descriptor identity and independent conformance evidence reference/status. Keep absent versus explicitly unknown distinct, retain original opaque labels and preserve prior editions.

# Testing

**NotRun.** Local synthetic descriptor fixture: Synthetic R1 report cites T1/V1 and R2 cites T1/V2; review E1 names R1/V1. R2 remains independently unresolved without changing report facts or publication status. Also retain scoped staging and evidence separation from [I02](../../../../INTEGRATIONS-ACCEPTANCE-169.md#i02). Neither the case nor this contract is runtime evidence or a standards-conformance result.
