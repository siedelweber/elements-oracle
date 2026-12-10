# Values and their reading documents · `guide:oracledocs:concept`

## A document and the things it names · `sec:oracledocs:association`

**Recall (Association, not acquisition)** · `recall:oracledocs:association` A Doc is a published document with immutable fields and bytes; its Type is the checked value that borrows that Doc and the semantic subjects it depends on (`[PEERNETWORK-rule:identity:domain-association]`). Association checks that the supplied subjects have the names recorded in the Doc. It fetches nothing: acquiring a missing subject is work for the caller, before association can finish.

**Counterexample (Alive but wrong)** · `cex:oracledocs:lifetime` A predecessor may remain alive for the entire borrow and still be the wrong predecessor. Its lifetime makes the reference usable, not correct. Entry association must compare its name with the recorded one (`recall:oracledocs:association`), (`[PEERNETWORK-inv:identity:document-reference]`).

**Definition (A named declaration set)** · `def:oracledocs:key-set` A KeySet document contains a nonempty, sorted, duplicate-free list of opaque 32-byte words, called digests in the family vocabulary. This name gives the reading no hash operation or interpretation of those words (`def:oraclelaw:declaration`). The document carries no transaction identity or other producer provenance, so equal lists share the same document name. Windows refer to those names instead of expanding a digest set separately for every token (`cor:oraclesummary:rectangles`).

**Convention (An empty declaration needs no object)** · `conv:oracledocs:empty-set` An empty digest set has no KeySet reference. An empty window remains an empty list of references; it is not a reference to a special empty document (`def:oracledocs:key-set`). This keeps absence of declarations distinct from missing required bytes.

**Example (Equal declarations)** · `ex:oracledocs:equal-sets` Two transactions declaring the same digest list give one KeySet name. Their window incidences still decide where that name appears (`def:oracledocs:key-set`). Conversely, two different lists of set names can have the same digest union and still require a row replacement: the chosen row representation compares the lists, not expanded unions (`cex:oracleanswers:grouping`).

**Schema (KeySet fields)** · `schema:oracledocs:key-set` The KeySet envelope has three positions: the exact namespace, an unsigned version triple and a nonempty array of digests. Its selected profile requires strict adjacent byte order, which supplies both sorting and uniqueness (`def:oracledocs:key-set`). The exact wire grammar belongs to the design, with these fields and predicates fixed as its subject (`outlook:domains:design`).

**Calculation (One digest)** · `calc:oracledocs:key-set-size` In the selected family `org.peer-network.test.oracle.key-set` at stamp [0,0,0], the namespace has 36 ASCII bytes (`[PEERNETWORK-def:identity:oracle-prefix-wire]`). The envelope costs 1 byte for the map head, 3 for its keys, 2+36 for the namespace text, and 1+3 for the version array: 46 bytes. With u(k) the preferred array-head width and each digest costing 2+32 = 34 bytes, the full size is 46+u(k)+34k; one digest therefore gives 46+1+34 = 81 bytes (`schema:oracledocs:key-set`). The selected name recipe uses ordinary BLAKE3 on all those bytes, without an extra prefix or salt (`[PEERNETWORK-rule:identity:oracle-prefix-names]`). This arithmetic supplies neither an independently computed hash vector nor naming or publication admission, which remains with the consumer's identity and publication owners (`open:oracledocs:records`).

**Definition (The complete named-set collection)** · `def:oracledocs:exact-sets` ExactSets names the checked collection of exactly the distinct KeySet documents required by a publication's rows. Its wrapper owns an ordered list of references and borrows the set Docs; assembly rejects missing, duplicate or extra subjects and compares every name (`recall:oracledocs:association`), (`def:oracledocs:key-set`). Owning that list does not make the wrapper own or acquire the documents.

**Signature (Independent borrows)** · `sig:oracledocs:borrows` Entry, the publication that extends a prefix, borrows its own Doc, its predecessor, an ExactSets wrapper and the set Docs reached through that wrapper. Prefix names the associated Origin-or-Entry value used as predecessor. These are separate lifetimes: the wrapper can be temporary even when its subjects live longer (`def:oracledocs:exact-sets`). The shape in (`listing:oracledocs:borrows`) shows those loans, not an admitted derive attribute or allocation policy. A dependency-free KeySet Type aliases its Doc.

**Listing (Association shapes)** · `listing:oracledocs:borrows`

```text
Entry<'doc, 'previous, 'collection, 'sets>
    own document:       &'doc EntryDoc
    predecessor:        &'previous Prefix
    named-set wrapper:  &'collection ExactSets<'sets>
ExactSets<'sets>
    owns the ordered reference list
    each subject:       &'sets KeySetDoc
KeySet = KeySetDoc
```

## The prefix and its changes · `sec:oracledocs:prefix`

**Definition (Origin)** · `def:oracledocs:origin` Origin carries the zero word, the complete positive opaque-target totals and the complete first token/key rows of the contract model. It has no predecessor, but borrows the distinct KeySets named by its token rows (`def:oracledocs:key-set`), (`def:oraclelaw:model`), (`def:oraclelaw:projection`), (`def:oraclelaw:tokens`). The token domain includes the marker and recognized tokens with empty keys; the target domain is independent and can be empty. This information serves the reading through publications or keyed answers (`dec:domains:publications`); admission of its concrete replacement form remains (`open:oracledocs:records`).

**Definition (Entry)** · `def:oracledocs:entry` Entry names its immediate predecessor and carries a nonzero word, positive target-total changes, complete new token/key rows and whole replacement lists of KeySet names. A first positive contribution introduces its target independently of token discovery; further positive contributions increase its total. PrefixName names only Origin or Entry, never KeySet (`def:oracledocs:origin`). The fold applies those changes without asking how evaluation obtained them (`def:oracleanswers:fold`). This specifies information, not a revised wire tuple (`open:oracledocs:records`).

**Convention (Canonical public order)** · `conv:oracledocs:order` Target keys, set names and opaque words order their literal bytes. Token rows retain display-order asset spelling as a distinct role. Amounts retain exact whole-number meaning; the existing magnitude convention is minimal nonempty big-endian bytes (`[PEERNETWORK-def:identity:oracle-prefix-wire]`). Separating target totals from token rows requires the coordinated family replacement under (`open:oracledocs:records`); this convention supplies no new tuple or namespace.

**Example (Public asset spelling is not target conversion)** · `ex:oracledocs:asset-order` A raw token asset beginning `03` and followed by 31 zero bytes becomes 31 zero bytes followed by `03` in a public token row. An opaque target or digest with those same original bytes does not reverse (`conv:oracledocs:order`). Matching a target with an Actor's display-order asset is the consumer's association, not the oracle's token conversion (`conv:oraclesummary:burn-order`).

## Bytes that can be relied on · `sec:oracledocs:exactness`

**Requirement (Exact reading)** · `req:oracledocs:exact` Read the complete canonical bytes under the exact family, profile and predicate, check the expected name when supplied, and apply the form's semantic field and representation rules (`schema:oracledocs:key-set`), (`conv:oracledocs:order`), (`[PEERNETWORK-rule:identity:oracle-prefix-profile]`), (`[PEERNETWORK-rule:identity:oracle-prefix-names]`), (`[PEERNETWORK-def:identity:oracle-prefix-wire]`). The general staged exact read belongs to the shared transport packages whose source (`dec:odesign:transport-source`) selects. Do not silently sort, normalize or repair an input into another document. Construction that deliberately canonicalizes values is a different operation from accepting claimed published bytes.

**Requirement (Sealed publication)** · `req:oracledocs:sealed` Construction may refuse before sealing. Once sealed, byte and name access has no ordinary failure and agrees with the sealed fields and fixed references (`[PEERNETWORK-inv:identity:document-name-bytes]`), (`[PEERNETWORK-inv:identity:document-reference]`). This is a requirement on our writer, not a reason to trust bytes encountered later in storage.

**Justification (A writer defect is not an operand)** · `just:oracledocs:writer` If a cached name disagrees with the writer's sealed bytes, no argument from the caller can repair the disagreement. Reporting an input refusal would hide a defect in the promise made by (`req:oracledocs:sealed`).

**Non-example (Stored bytes are not internal values)** · `nonex:oracledocs:external` Bytes restored from outside the crate, including the database through the consumer's shim, are read exactly and checked for consistency even when the program originally wrote them. Trust in that service does not turn serialized bytes into a checked internal value (`assum:composition:components`), (`req:oracledocs:exact`). These checks establish correct restoration, not resource admission; no cap, grant or charge is added. A definition fixed in the executable has the separate treatment in (`just:practice:definition-fault`).

**Requirement (Mutants of representation)** · `req:oracledocs:mutants` Independent expected bytes and names must expose wrong family dispatch, an omitted field, partial hashing, a changed cached name, a substituted predecessor and a missed byte-order conversion (`req:oracledocs:sealed`), (`req:oracledocs:exact`). The evaluator and reader share these type codecs, so agreement between those two users alone would miss a common defect (`cav:oracleanswers:shared-types`).

**Open Question (Concrete family and publication admission)** · `open:oracledocs:records` The independent target-total and token/key Origin and Entry bodies, namespaces and naming recipes are selected by (`dec:opublish:independent-forms`), (`conv:opublish:profiles`) and (`def:opublish:recipes`), as the consumer's (`[PEERNETWORK-def:identity:oracle-prefix-wire]`) and (`[PEERNETWORK-rule:identity:oracle-prefix-names]`) also state, realizing (`def:oracledocs:origin`) and (`def:oracledocs:entry`). Admission of their concrete forms and publication remains open; no combined-row reader is an implementation of the independent-domain model. KeySet's nonempty opaque-word form and exact borrowed subject association remain (`def:oracledocs:key-set`), (`[PEERNETWORK-def:identity:oracle-prefix-documents]`). The oracle-reading domain supplies schema providers and implementation evidence under that design; consumer identity/publication owners retain naming and publication admission after examining the family dossiers, sibling-role comparisons, independent vectors and implementation evidence; pinned integration remains owed, and shared-foundation owners retain concrete pattern admission (`[PEERNETWORK-open:identity:oracle-prefix-admission]`), (`[PEERNETWORK-amend:identity:oracle-family-dossiers]`). Storage or regeneration does not change those obligations (`dec:domains:publications`).
