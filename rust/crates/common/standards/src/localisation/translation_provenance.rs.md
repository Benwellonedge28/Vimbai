## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Translation edition provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns binding authorized translated metadata to exact source edition and language.

# Does not own

This file does not own asserting textual equivalence or extending redistribution rights.

# Invariants

A translation references original edition and independent release eligibility. Public translated title does not authorize sharing either text.

# Integration

~~~text
Qualified source and translated edition descriptors
   ↓
Translation edition provenance
   ↓
Localized citation view
~~~

# Scalability

Page requested language editions under scope.

# Determinism

Pin translator/source relation and release evidence.

# Resource safety

Do not expose restricted translated body in citation export.

# Errors

TranslationUnverified and ContentWithheld differ.

# Serialization

Store language, translation edition and original evidence references.

# Testing

**Proposed; NotRun.** Restricted originals/translation yield approved citation metadata only.
