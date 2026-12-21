# Ownership

This file owns the inline-XBRL family presentation-reference and linked structured-representation descriptor. The [pinned master](../../../../INTEGRATIONS-DESIGN.md) explicitly declares `src/standards/reporting/inline_xbrl/` at line 920; [immutable owner pin](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L920). Under the approved design-only scope, this necessary module-entry contract gives the declared directory a precise bounded responsibility. It is not an already named Rust source file, implemented capability or addition of speculative descendants.

# Does not own

This file does not own a parser, external service, transport, submission, authentication, actual schema or standards validation, legal or accounting meaning, or authoritative business state. The originating owner retains the source artifact, canonical schema and separately supplied review evidence.

# Invariants

A declared presentation artifact reference and a separate linked structure reference remain distinct opaque metadata, each with its own edition. One reference cannot prove the other is complete or consistent. Store supplied relationship-review evidence without interpreting report content.

Master lines 934–958 assign exchange-format binding and interoperability-profile scope, not duplicate financial meaning. Conformance metadata is a reference to separately qualified evidence; a declared edition, catalogue entry, or successful metadata review does not establish conformance or advertise support.

# Integration

```text
Frozen original reference + supplied family representation evidence
   ↓
inline xbrl descriptor entry
   ↓
Read-only interoperability profile and reconciliation catalogue
```

# Scalability

No semantic limit is imposed on legitimate scoped representation descriptors. Page catalogue reviews within configured data and memory budgets; return an explicit incomplete result and preserve source references, never infer missing evidence from partial coverage.

# Determinism

Pin presentation, structured-reference pair and their declared editions; preserve unresolved link evidence when only one reference is supplied. Do not use the current clock, external authorities or defaults to replace a historical edition.

# Resource safety

Use safe Rust, checked lengths and immutable scoped references. Retain minimal inert metadata only; enforce configured review budgets and cooperative cancellation. No live payload inspection, request, external network, parser or domain mutation.

# Errors

PresentationReferenceUnknown, StructureReferenceUnknown, LinkEvidenceMismatch, ReviewUnqualified, BudgetExceeded. Preserve unknown, invalid and conflicting source evidence separately; unsupported representation remains unresolved rather than taking a substitute family.

# Serialization

Version presentation reference and edition, structured-representation reference and edition, relationship evidence pointer, plus original source scope, descriptor identity and independent conformance evidence reference/status. Keep absent versus explicitly unknown distinct, retain original opaque labels and preserve prior editions.

# Testing

**NotRun.** Local synthetic descriptor fixture: Synthetic I1 has presentation P1/V1 and structure S1/V1, while I2 has P2/V1 and no supplied structure. Keep I2 linkage unknown rather than substituting S1; no report qualification or rendering. Also retain scoped staging and evidence separation from [I02](../../../../INTEGRATIONS-ACCEPTANCE-169.md#i02). Neither the case nor this contract is runtime evidence or a standards-conformance result.
