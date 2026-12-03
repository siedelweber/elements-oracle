# From evidence to an oracle answer · `guide:odesign:design`

**Motivation (Keep the subject through the calculation)** · `mot:odesign:answer` A transaction can be correctly decoded and still be the wrong transaction for an answer. A stored amount can be exact and still belong to another branch. This design keeps the subject attached as evidence becomes a summary, the summary becomes retained changes, and those changes supply a reading. The governing properties are sufficient evidence, retained grounds and the distinction between missing information and a negative answer (`inv:oraclegraph:evidence`), (`inv:oracleanswers:grounds`), (`inv:composition:missing`).

**Preamble (What is realized here)** · `pref:odesign:scope` This set realizes the oracle law for a routed marker and its complete token model. It includes the public vector, demand-loaded state, retention through the consumer's shim, the independent fold and four comparisons, and the caller's claim, limits and judgement. It realizes the law within this design rather than creating another law set. Chain operation and the construction of marker transactions remain separate subjects (`rec:domains:completion`), (`rec:oraclelaw:standing`), (`dec:practice:design-homes`), (`outlook:composition:construction`).

**Roadmap (Follow the value)** · `preview:odesign:documents` Begin with evidence and its constructor boundary (`dec:oevidence:ladder`), then follow settlement and advancement (`def:oengine:transition`). The working summary and canonical records explain what survives (`model:ostate:summary`), and the storage port explains when it may answer (`proposal:ostore:port`). Publications and reading describe the two routes to the same comparisons (`def:opublish:families`), (`sig:oreading:prepare`). The caller boundary and verification close the set (`sig:oborder:drive`), (`crit:overify:checks`).

## Responsibilities · `sec:odesign:responsibilities`

**Inventory (Five libraries)** · `reg:odesign:crates` oracle-reading-types owns Origin, Entry, KeySet and their names; oracle-reading owns the fold, preparation and comparisons. elements-witness-types owns native evidence values, verification witnesses and ChainReads. elements-oracle owns the kernel, driver, semantic records and projection port. elements-operations implements daemon exchanges. These are crate responsibilities, not selected source paths (`dec:composition:crates`), (`dec:composition:ports`), (`open:practice:code-home`).

**Decision (Modules at the seams)** · `dec:odesign:modules` Divide elements-oracle into predicates, settlement, advance, state, records, driver and border modules. Keep fold, preparation and comparison in oracle-reading, and family construction and association in oracle-reading-types. The kernel consumes checked supplied values; the driver obtains them. Sharing type definitions does not permit the reading to reuse the evaluator's working algorithms (`proposal:composition:kernel-boundary`), (`arg:composition:separation`), (`cav:oracleanswers:shared-types`).

**Inventory (Shared foundations)** · `reg:odesign:foundations` Use the shared document association, envelope, CBOR grammar, hashing and schema facilities beneath the domain types, and the admitted native derivation primitives beneath witness verification. A common package name is insufficient: both resolved dependency graphs must select the same foundation source identity. Concrete pins and the toolchain remain implementation admissions, rather than a second local encoding stack (`open:composition:pattern`), (`warn:composition:source-identity`), (`[PEERNETWORK-rule:identity:domain-association]`).

**Decision (One home for daemon exchange)** · `dec:odesign:exchange` The development-chain design's node document owns the shared exchange part of elements-operations: credential custody, bounded transport decoding and effect classification. This design specifies only the oracle's read needs and their verification. Its callers receive no construction, broadcast or signing capability (`proposal:chainops:ports`), (`proposal:chainops:crates`), (`dec:composition:operations`), (`sig:oevidence:reads`).

**Explanation (Read the arrows as dependencies)** · `expl:odesign:edges` Composition connects the libraries and polls their effects; it does not become an interpreter of the oracle law. The dependency display makes the absent edge important: neither the kernel nor the reading depends on the daemon adapter, and no consumer epoch type crosses into either working library (`expl:composition:edges`), (`def:chaincap:composition`).

**Diagram (Libraries and supplied ports)** · `diag:odesign:dependencies`

```text
composition --> oracle-reading --> oracle-reading-types
composition --> elements-oracle --> oracle-reading-types
                              --> elements-witness-types
composition supplies ProjectionStore to elements-oracle
elements-operations implements ChainReads from elements-witness-types
shared foundations sit beneath the type libraries
```

## Boundaries and examination · `sec:odesign:standing`

**Gate (Design around admitted seams)** · `gate:odesign:seams` Native Type/Doc representation and the reading documents' collection, sum, bounded-integer and array-body forms await the shared-foundation owners' pattern admission. Semantic predicates and private record framing are specified here; no local substitute document codec bypasses that hold. A stopped scope has no release operation in this design: the recovery mechanism remains held separately (`open:composition:pattern`), (`open:composition:recovery`), (`dec:ostate:codec`), (`open:odesign:pattern`), (`open:odesign:recovery`).

**Requirement (Mechanisms preserve their named properties)** · `req:odesign:invariants` Evidence constructors preserve (`inv:oraclegraph:evidence`); canonical changes preserve (`inv:oraclestore:same-records`); versioned retention preserves (`inv:oraclestore:retained-history`); exact completion preserves (`inv:oraclestore:complete-movements`). Answer bases preserve (`inv:oracleanswers:grounds`), outcome and arithmetic boundaries preserve (`inv:composition:missing`) and (`inv:composition:exact-amounts`), and preparation followed by the four predicates preserves (`inv:oracleread:four-comparisons`). Their concrete checks are collected in (`verif:overify:invariants`); the chain's stock mechanism belongs to its own design.

**Record (Examination of the design set)** · `rec:odesign:completion` This record covers README.md, evidence.md, evaluation.md, state.md, storage.md, publications.md, reading.md, boundary.md and verification.md. The covered design is finished against (`crit:practice:finished-set`): its paragraph kinds, structural mints, arguments and citation routes have been examined, with the following held boundaries explicit. The affected native and publication forms remain held by (`open:odesign:pattern`), streaming sealed publication by (`gate:opublish:sealed-route`), and stopped-scope recovery design by (`open:odesign:recovery`). Consumer admission of the store, result guard, maxima and family records holds durable service and external publication, not the pure algorithms (`open:odesign:store`), (`open:odesign:adapter-bounds`), (`open:odesign:families`). Source identity, toolchain and code home hold implementation (`open:odesign:implementation`). No implementation is claimed, and a guide must not treat a held form as a decided interface (`rule:practice:development-order`).
