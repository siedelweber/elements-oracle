# Contributing · `guide:practice:contributing`

**Preamble (A change has a reason)** · `pref:practice:change-with-reasons` A contribution changes what this repository says, establishes or does. Begin with the reason and the evidence it needs, so someone else can follow the grounds for accepting it (`goal:practice:answer-with-reasons`). The steps of a change are in (`alg:practice:change`); the sections below explain their reasons.

## Make the reasoning visible · `sec:practice:reasoning`

**Principle (Review is the main check)** · `prin:practice:review-confidence` Review is the main check: it examines why a property holds and where its premises enter. The architecture makes that reasoning local (`arg:practice:local-reasoning`); adoption states what must be preserved (`rule:practice:invariant-adoption`); deliberate failures challenge the checks (`rule:practice:invariant-tests`). The final explanation of a change belongs to its reviewer (`rule:practice:commit-writer`). A passing check does not replace the reasoning.

**Argument (Responsibility makes reasoning local)** · `arg:practice:local-reasoning` If acquiring evidence, interpreting it and comparing a publication have distinct owners, a change to one can be examined at the boundary it affects. If they are entangled, agreement can conceal a shared assumption. The planned split (`proposal:practice:crate-plan`) is therefore part of making review possible, not merely a way to distribute code into packages.

**Warning (Confidence without a subject)** · `warn:practice:confidence-substitution` A green check is easy to carry farther than its evidence. When the claim grows but its evidence stays the same, examine the missing argument. The checker limit (`obs:practice:linter-boundary`), the mock limit (`cav:practice:mock-evidence`) and an unexplained commit (`warn:practice:history-without-reasons`) give concrete cases.

## How the work grows · `sec:practice:development`

**Definition (Document stages)** · `def:practice:document-stages` A concept fixes meaning, premises and boundaries; a design assigns responsibilities and mechanisms; a guide makes the designed boundary buildable. These are the successive subjects of (`rule:practice:development-order`).

**Rule (Development order)** · `rule:practice:development-order` The order holds across all domains, including oracle reading, Elements evaluation and development-chain operation, with their shared boundaries. Finish the concept set, fully labelled and cross-referenced, before designs; finish the design set on the same terms before guides. Implementation begins after the first domain guide is finished. Use (`def:practice:document-stages`) and (`crit:practice:finished-set`); these two introductory documents finish none of those stages.

**Criterion (A finished set)** · `crit:practice:finished-set` A set is ready for the next stage in (`rule:practice:development-order`) when its paragraphs have fitting mints and its statements lead to their grounds, consequences, examples or limits, or explain why they stand alone. Citations resolve; open decisions name who decides and what waits. The census (`verif:practice:paragraph-census`) and kind examination (`req:practice:kind-review`) check the text; review examines its reasoning (`prin:practice:review-confidence`). The record in (`rule:practice:completion-record`) makes that examination findable; a clean label check alone is not completion.

**Rule (Recording completion)** · `rule:practice:completion-record` The set's entry document names the covered documents and records their completed examination against (`crit:practice:finished-set`). Record outstanding decisions and what waits on them, as illustrated by (`ex:practice:finished-set`), so the next stage does not treat an open choice as settled.

**Example (A set's entry document)** · `ex:practice:finished-set` A concept entry names the reading, evaluation and chain concepts, cites their shared boundaries, and records that their kinds, links and arguments were examined. An open choice names its owner and the work it holds. This supplies the record required by (`rule:practice:completion-record`), without claiming that the open choice was decided.

**Fact (Declared document homes)** · `fact:practice:document-homes` [.linter/owners.toml](.linter/owners.toml) admits docs/ for documents and adr/ for records. Concepts, designs and domain guides can live under docs/; adoption decisions can live under adr/ (`rule:practice:invariant-adoption`). The packages/ subtree belongs to ELEMENTSORACLE under (`dec:practice:code-home`); the concept homes are (`dec:practice:concept-homes`).

**Decision (Concept documents' homes)** · `dec:practice:concept-homes` The oracle concept lives in docs/concepts/oracle/, the development-chain concept in docs/concepts/devchain/, the marker-construction concept in docs/concepts/marker/, the declaration concept in docs/concepts/declaration/, the author-token construction concept in docs/concepts/author-token/ (`dec:tokenmake:home`), the lineage-realization concept in docs/concepts/lineage/ (`dec:lineageconcept:home`) and the burn-construction concept in docs/concepts/burn/ (`dec:burnmake:home`). The oracle's law lives beneath its domain in docs/concepts/oracle/law/. Each set has README.md as its entry and the other documents beside it. Navigation cites statement labels, so moving a file changes no reference (`rule:practice:label-stability`). These homes refine (`fact:practice:document-homes`); the code home is fixed by (`dec:practice:code-home`).

**Decision (Design documents' homes)** · `dec:practice:design-homes` The oracle design lives in docs/designs/oracle/, the development-chain design in docs/designs/devchain/, the declaration design in docs/designs/declaration/, the author-token construction design in docs/designs/author-token/, the lineage-realization design in docs/designs/lineage/ (`arg:ldesign:home`) and the burn-construction design in docs/designs/burn/ (`arg:bdesign:home`), each with README.md as its entry and the other documents beside it. Evaluation and reading realize the law within the oracle design rather than a separate design set. These homes follow the domain boundaries of (`dec:practice:concept-homes`) and the stage distinction in (`def:practice:document-stages`); the separate code-home decision is (`dec:practice:code-home`).

**Decision (Guide documents' homes)** · `dec:practice:guide-homes` Domain guides live under docs/guides/, with oracle guides under docs/guides/oracle/, development-chain guides under docs/guides/devchain/ and construction guides under docs/guides/construction/ (`arg:bguide:home`). Each guide has a subject subdirectory and a README.md entry beside its supporting documents; the reading guide lives in docs/guides/oracle/reading/. Each guide records its own examination under (`rule:practice:completion-record`). These homes continue the domain and stage distinctions of (`dec:practice:design-homes`) and leave the code home to (`dec:practice:code-home`).

**Decision (Code home and shared toolchain)** · `dec:practice:code-home` A Cargo workspace is adopted in this repository, with one directory per crate under packages/, owned by ELEMENTSORACLE. Workspace packages use edition 2024 and AGPL-3.0-only, and publish = false keeps release subject to an explicit release decision (`dec:practice:licence-text`); the virtual root uses resolver 3. rust-toolchain.toml selects the same rolling nightly channel as peer-network-rs, with rustfmt and clippy, not an immutable compiler revision. Documents and code share a repository, label check and history; the two repositories take each other's crates at fixed commits and share foundations, so one compiler selection avoids choosing two behaviours for the same code. The packages/ partition brings Rust source under the declared label and test policies, but a clean check without code establishes no source coverage (`fact:practice:document-homes`), (`obs:practice:linter-boundary`). Shared transport source selection is settled by (`dec:odesign:transport-source`); other unselected foundations still need their separate source decision before they enter (`open:odesign:implementation`); implementation still follows the completed guide for its subject (`rule:practice:development-order`).

## Give the reason a home · `sec:practice:statement-homes`

**Motivation (Memory of reasons)** · `mot:practice:label-memory` Labels let a later change find the reason it is about to disturb. A definition can lead to the argument that uses it, a warning to the case that exposes it, and a decision to its limits. That web is the point of naming statements, as the insight in AGENTS.md explains (`intuit:foundation:kind-is-the-thinking`).

**Definition (Prose paragraph)** · `def:practice:prose-paragraph` A prose paragraph is a block of running sentences, bounded by blank lines or a displayed block. Its head, mint and body occupy one source line. A heading or display is not itself a prose paragraph; prose around or inside displays follows (`conv:practice:display-boundaries`) and (`rule:practice:displayed-prose`). This is the unit counted by (`verif:practice:paragraph-census`).

**Convention (Display boundaries)** · `conv:practice:display-boundaries` Put a blank line before and after each display and its identifying head. This makes the paragraph boundaries in (`def:practice:prose-paragraph`) visible in source. Put the head immediately before the display, outside any fence, in the form used by (`tab:practice:direction-kinds`) and (`listing:practice:occurrences`).

**Rule (Prose around displays)** · `rule:practice:displayed-prose` Lists and tables may enumerate names, values, short phrases and citations. A sentence, reason or instruction in an item or cell becomes its own headed paragraph under (`rule:practice:paragraph-mint`). Introduce every display with such a paragraph. Prose resumed after a display opens another paragraph, even when it continues the same argument. The display also has its own identity under (`rule:practice:structural-separation`).

**Rule (Paragraph mint)** · `rule:practice:paragraph-mint` Every prose paragraph opens an environment with exactly one non-structural label at its bold head, giving its reason a home (`mot:practice:label-memory`). Split different kinds of statement as in (`ex:practice:split-paragraph`), using (`def:practice:prose-paragraph`). The linter misses omissions; (`verif:practice:paragraph-census`) checks them.

**Rule (Structural separation)** · `rule:practice:structural-separation` Titles, divisions and displays each carry a structural mint of their own, in addition to the non-structural mint of their introducing prose (`rule:practice:paragraph-mint`). Titles use the declared Document extension, such as guide; sections use sec. Tables, fenced listings, lists, figures and diagrams follow (`conv:practice:display-kinds`). These identities stay separate for the reason in (`just:practice:separate-identities`).

**Convention (Naming displays)** · `conv:practice:display-kinds` Use Table/tab for a table, Listing/listing for a fenced code or text listing, Figure/fig for a figure and Diagram/diag for a diagram. A bullet or numbered list of data is an Exhibit/exhibit; its items do not each mint. Other displayed objects use their registered kind (`[PEERNETWORK-conv:kinds:displays]`). All these mints count as structural here, although Listing belongs to the registry's computation family. A bare bold head names the object; explanation belongs in the introducing paragraph (`rule:practice:displayed-prose`).

**Justification (Separate identities)** · `just:practice:separate-identities` A division or display may remain while its explanation changes, and an argument may move without changing its meaning. Separate names let a citation distinguish the object from what is being said about it (`rule:practice:structural-separation`).

**Example (One paragraph becomes two)** · `ex:practice:split-paragraph` “Give prose its own mint, because the division may stay while its argument changes” combines a duty with its reason. Here the duty is (`rule:practice:structural-separation`) and the reason is (`just:practice:separate-identities`); each points to the other. The split lets a citation ask either what to do or why.

**Explanation (Choosing a kind)** · `expl:practice:kind-choice` A kind says what a statement is doing: reporting a fact, taking a premise, undertaking a promise or leaving a choice open. Choose from the whole registry (`[PEERNETWORK-sig:kinds:registry-data]`), not a short house list. The distinctions in (`crit:practice:kind-fit`) help with easily confused directions.

**Criterion (A fitting kind)** · `crit:practice:kind-fit` Ask what the reader is being asked to accept. If another kind would leave that question unchanged, the paragraph needs more thought (`intuit:foundation:kind-is-the-thinking`). The six distinctions in (`tab:practice:direction-kinds`) help apply (`expl:practice:kind-choice`); they do not extend the registry. For conditions and caveats, use (`prin:practice:conditions-and-caveats`).

**Table (Six kinds of direction)** · `tab:practice:direction-kinds`

|Kind|What is at issue|Local example|
|----|----------------|-------------|
|Rule|Permitted or required conduct|(`rule:practice:paragraph-mint`)|
|Requirement|A demanded property of a deliverable|(`req:practice:kind-review`)|
|Convention|A chosen working form among alternatives|(`conv:practice:invariant-predicates`)|
|Principle|A governing reason for the practices|(`prin:practice:review-confidence`)|
|Procedure|Actions in their order|(`alg:practice:change`)|
|Gate|A requirement before proceeding|(`gate:practice:label-check`)|

**Principle (Conditions and caveats)** · `prin:practice:conditions-and-caveats` A condition is what must be met for a statement to hold; a caveat is what a reader needs to know beside a statement and changes nothing of its truth; what fixes the statement's subject is neither and belongs to its definition. Ask of each item: if it failed, would the statement lose its warrant? Then it is a condition. If the statement would stand and only something a reader might conclude from it would not, it is a caveat (`ex:practice:check-condition-and-limit`), (`nonex:practice:condition-subject`), (`cav:practice:failed-hypothesis`).

**Example (Passing and relying on a check)** · `ex:practice:check-condition-and-limit` Clean label and formatting results are conditions of passing the current gate (`gate:practice:label-check`): a failed check means that gate has not passed. A clean check can still admit a false argument (`obs:practice:linter-boundary`); that caveat leaves the successful check intact and defeats the inference that its success proves the argument. These are the two roles distinguished by (`prin:practice:conditions-and-caveats`).

**Non-example (The subject and another subject)** · `nonex:practice:condition-subject` That a prose paragraph is bounded by blank lines or a display defines it (`def:practice:prose-paragraph`); it is neither a condition nor a caveat of a statement about paragraphs. That a node accepts a block is no condition of the block's validity: a valid chain may still be refused, which a reader of a claim of validity needs to know as a caveat, not as a premise (`prin:practice:conditions-and-caveats`).

**Caveat (Failure need not refute the conclusion)** · `cav:practice:failed-hypothesis` Failure of a sufficient hypothesis removes that guarantee, not necessarily the conclusion; missing evidence may leave the conclusion unknown. The question in (`prin:practice:conditions-and-caveats`) therefore tests the stated dependence, not its converse. It does not by itself decide whether a premise is assumed, established or required of a caller, or whether a useful caution is best written as a warning or a remark (`crit:practice:kind-fit`).

**Requirement (The kind question)** · `req:practice:kind-review` A review counts and lists the registry kinds used and examines their fit by (`crit:practice:kind-fit`). Expect breadth, but prefer an honest repeated kind to an ornamental one. The count makes the choices inspectable; it is not a quota or a verdict on understanding.

**Notation (Label forms)** · `ntn:practice:label-forms` Labels have the lowercase form ``kind:area:name`` with hyphens permitted in the name (`[PEERNETWORK-lang:labels:label-language]`). Bare single backticks mint at a head; enclosing parentheses cite locally; a bracketed registered prefix selects an import (`[PEERNETWORK-inf:labels:same-owner-citation]`), (`[PEERNETWORK-inf:labels:imported-citation]`). Double backticks and fences display spellings only. See (`ex:practice:occurrence-forms`).

**Example (Occurrence forms)** · `ex:practice:occurrence-forms` The notation in (`ntn:practice:label-forms`) distinguishes the occurrences in (`listing:practice:occurrences`). This paragraph explains the example; the separate Listing head identifies its displayed text, as (`rule:practice:structural-separation`) requires.

**Listing (Label occurrences)** · `listing:practice:occurrences`

```text
Mint: **Goal (An answer with its reasons)** · `goal:practice:answer-with-reasons`
Local citation: (`goal:practice:answer-with-reasons`)
Imported citation: (`[PEERNETWORK-rule:compatibility:pre-one]`)
Displayed spelling only: ``goal:practice:answer-with-reasons``
```

**Convention (Areas)** · `conv:practice:areas` An area names a subject at its first definition, not its current filename (`[PEERNETWORK-inf:labels:authorship-warrant]`). These two documents use practice for how this repository develops and explains its work; the pinned import does not use it. A domain's concept and design may share an area. An area is not an owner prefix; confusing the two risks (`warn:practice:mirrored-labels`).

**Warning (Mirrored labels)** · `warn:practice:mirrored-labels` If a local label equals an imported label, omitting the import prefix silently selects the local statement. Resolution cannot catch that mistake. The area in (`conv:practice:areas`) avoids it here; renewal rechecks the overlap (`alg:practice:registry-renewal`). AGENTS.md keeps its foundation labels as written; that is no permission to copy imported spellings.

**Rule (Stable names)** · `rule:practice:label-stability` A label follows its statement across file moves; its area names the subject of its first definition (`conv:practice:areas`). Rename only for a deliberate change of meaning or subject, updating affected citations together. A stable spelling preserves a route, not unchanged text (`mot:practice:label-memory`). Historical mentions keep their old spelling (`cav:practice:commit-mentions`). An imported owner's prefix changes through (`alg:practice:registry-renewal`).

**Fact (Imported registries)** · `fact:practice:imported-registry` [.linter/imports/peer-network.toml](.linter/imports/peer-network.toml), [.linter/imports/descriptor-wallet.toml](.linter/imports/descriptor-wallet.toml) and [.linter/imports/pn-transport.toml](.linter/imports/pn-transport.toml) hold the exports of peer-network-rs, descriptor-wallet and pn-transport at their respective source.commit values. [.linter/owners.toml](.linter/owners.toml) registers PEERNETWORK, DESCRIPTORWALLET and PNTRANSPORT for citations from ELEMENTSORACLE. These identify names, subject to (`cav:practice:citation-and-adoption`); the exports use the common kinds relation in .linter/environments.toml. Renewal is (`alg:practice:registry-renewal`); independent source retrieval uses (`fact:practice:source-location`).

**Fact (Imported source locations)** · `fact:practice:source-location` The public sources for (`fact:practice:imported-registry`) are [peer-network-rs](https://github.com/siedelweber/peer-network-rs), descriptor-wallet and pn-transport. Each exported registry's source.commit identifies its selected revision for independent retrieval and reading under (`cav:practice:citation-and-adoption`); renewing a revision follows (`alg:practice:registry-renewal`). pn-transport's public address and selected revision are recorded by (`dec:odesign:transport-source`). No public retrieval address for descriptor-wallet is recorded here; its registry's full source.commit identifies the revision to retrieve.

**Caveat (A citation is not adoption)** · `cav:practice:citation-and-adoption` A resolving imported citation establishes a place in that exported registry. It does not establish truth, unchanged content, or adoption as a rule here. Read the source statement and say what reliance on it means; importing the neighbour's labels does not import its whole house (`fact:practice:imported-registry`).

**Procedure (Renewing an import)** · `alg:practice:registry-renewal` Replace the whole export and the kinds relation in .linter/environments.toml from the same selected source commit; the relations must agree. When the source root is renamed, update the registered owner, import, may_cite row and imported citation prefixes together to follow that export. This changes an owner selector, not local label names (`rule:practice:label-stability`). Read changed meanings even under retained spellings (`cav:practice:citation-and-adoption`), check for mirrored labels (`warn:practice:mirrored-labels`), and run (`gate:practice:label-check`). The commit records the source transition under (`conv:practice:commit-locators`).

## Put a preserved property to the test · `sec:practice:preserved-properties`

**Rule (Adopting an invariant)** · `rule:practice:invariant-adoption` Before asserting a property as an invariant, write it with kind inv, argue its premises and limits, and obtain the owner's explicit adoption. Record adoption as a labelled decision beside the statement or in adr/, with reciprocal citations (`ex:practice:adoption-record`). This makes the choice to require preservation visible to review (`prin:practice:review-confidence`). An assertion checks that choice; it does not make it (`rule:practice:assertion-labels`). The commit locates the adoption record rather than replacing it (`conv:practice:commit-locators`).

**Example (An adoption record)** · `ex:practice:adoption-record` Suppose a proposed invariant says that accepted entries have strictly increasing positions. Its adoption decision records the owner's adoption with its scope and grounds and cites the defining statement; that statement cites the decision back. An assertion cites the invariant, not the decision. This illustrates (`rule:practice:invariant-adoption`); it adopts no such property here.

**Observation (Adopted invariants and their homes)** · `obs:practice:current-invariants` Sixteen local invariants have reciprocal adoption decisions. The oracle graph holds evidence at establishment and reliance (`inv:oraclegraph:evidence`); its store holds deterministic records, retained history and complete movements (`inv:oraclestore:same-records`), (`inv:oraclestore:retained-history`), (`inv:oraclestore:complete-movements`); its answers hold their grounds (`inv:oracleanswers:grounds`) and the supplied-value fold state (`inv:oracleanswers:fold-state`), adopted in (`dec:oracleanswers:fold-state-adoption`). Composition holds missing-evidence distinctions in both domains and exact asset amounts (`inv:composition:missing`), (`inv:composition:exact-amounts`). Chain operation holds stock reconstruction (`inv:chainops:reconstructed-stock`). The lineage contract holds its fixed internal point as the even-y lift of the generator encoding's SHA-256 digest (`inv:lineagecontract:fixed-internal-point`). The reading's four comparison properties (`inv:oracleread:order`), (`inv:oracleread:frame`), (`inv:oracleread:authority`) and (`inv:oracleread:naming`) are adopted under (`dec:oracleread:four-comparisons-adoption`); their composition (`prin:oracleread:four-comparisons`) is a principle and is not counted as an invariant. The shared-chain concept (`guide:oshared:concept`) holds nonexclusive query and mutation with renewed branch reliance (`inv:ovision:shared-chain`), adopted in (`dec:ovision:shared-chain-adoption`). The resource concept holds the separation of tracking membership from ownership and readiness (`inv:oresource:description-not-authority`), adopted in (`dec:oresource:description-not-authority-adoption`), and cited by the challenge concept (`expl:ochallenge:capability`). These are the defining routes required by (`rule:practice:invariant-routes`), not evidence that an implementation already keeps them.

**Rule (Invariant routes)** · `rule:practice:invariant-routes` When adoption under (`rule:practice:invariant-adoption`) introduces an invariant in an unrouted place, add its route here in the same change; remove a route when its place retains no invariant. The current routes and adoption status are (`obs:practice:current-invariants`); keep that account and (`guide:oinv:concept`) consistent in the same change, including an entry for each newly adopted invariant even when its place is already routed.

**Rule (Labelled assertions)** · `rule:practice:assertion-labels` Every debug assertion cites the property adopted under (`rule:practice:invariant-adoption`), following (`[PEERNETWORK-rule:foundation:assertion-labels]`). Review examines whether the expression tests that property; the failure example is (`ex:practice:controlled-failure`). Cite the property's label, not this rule in its place.

**Convention (A shared predicate)** · `conv:practice:invariant-predicates` Generally express an invariant check as a const fn predicate used by the debug assertion and its tests. That makes the same condition available for inspection and deliberate violation. The debug assertion is absent from release builds; const fn alone does not remove a runtime call. Compiled definitions have the exception described in (`rule:practice:compiled-definitions`).

**Rule (Invariant tests)** · `rule:practice:invariant-tests` Exercise deliberately broken conditions and uncommon paths through (`def:practice:testing-harness`). Should-fail cases expose checks that accept everything (`ex:practice:controlled-failure`). A mock's evidence has the limits in (`cav:practice:mock-evidence`). State what a passing test establishes.

**Example (A check that must reject)** · `ex:practice:controlled-failure` A predicate that always returns true passes every ordinary success case. A should-fail case supplies a condition that violates the cited invariant and expects the assertion to reject it; it would expose that defective predicate (`rule:practice:invariant-tests`).

**Definition (Testing harness)** · `def:practice:testing-harness` The testing harness is the part of the design that gives mocks access to controlled violations and assertion paths without obscuring the code being examined. It makes the experiment in (`ex:practice:controlled-failure`) possible; it is not an alternative implementation of the argument.

**Caveat (What a mock establishes)** · `cav:practice:mock-evidence` A mock can demonstrate the response to the condition it supplies. It does not establish that the real dependency supplies that condition or behaves like the mock. Record that limit when interpreting the test, rather than turning a convenient substitute into evidence about the service it replaces (`warn:practice:confidence-substitution`).

## Definitions fixed in the program · `sec:practice:compiled-definitions`

**Rule (Compiled definitions)** · `rule:practice:compiled-definitions` Review immutable definitions fixed in the executable, alone and together, and retain compile-time checks. Where needed, check the definition and the choice of it once at first use, in a debug assertion citing the adopted invariant; a test reaches that use (`ex:practice:fixed-definition`). Release builds carry neither that check nor its record of having run. A release use needing a total representation waits for one, rather than hiding a fallible construction (`just:practice:definition-fault`). The predicate may be non-const where (`conv:practice:invariant-predicates`) does not fit; outside values remain distinct (`nonex:practice:outside-values`).

**Justification (No input refusal can repair it)** · `just:practice:definition-fault` A caller cannot repair a disagreement between definitions fixed in the executable. Calling it an input refusal, fallback or cached failure conceals the defect instead of exposing what the answer relies on (`goal:practice:answer-with-reasons`). That is the reason for (`rule:practice:compiled-definitions`), not permission to stop validating outside values.

**Example (A fixed definition)** · `ex:practice:fixed-definition` Suppose a built-in profile selects one of two built-in schemas. A first-use debug assertion checks that the selected schema is the profile's schema, and a test reaches that selection. A wrong selection is a defect in the executable, not a document the caller can repair (`just:practice:definition-fault`). This is the distinction checked by (`rule:practice:compiled-definitions`).

**Non-example (Outside values)** · `nonex:practice:outside-values` Supplied values, including output stored by the same program, are not fixed definitions of the executable. They keep public-contract validation even when producer and reader share source. Malformed or unsupported input is a caller-facing case, unlike the compiled disagreement in (`just:practice:definition-fault`).

## Remember why it changed · `sec:practice:commits`

**Definition (A commit's reason)** · `def:practice:commit-reason` A labelled statement records a reason that holds in a tree; a commit records why that tree differs from its parent or parents. Its subject helps a reader find the change, its body explains the transition, and Git's metadata records the identity under which it was accepted and when. That identity need not identify the writer of the work or message (`def:practice:acceptance-roles`). The message complements the living web of (`mot:practice:label-memory`); it does not replace a defining statement or its adoption record (`conv:practice:commit-locators`).

**Definition (Owner and maintainer)** · `def:practice:acceptance-roles` Repository policy decisions belong to the owner; the maintainer is that owner or a delegate authorized by the owner to publish accepted changes. The commit carries the designated maintainer's Git identity, and the maintainer signs it before publication (`gate:practice:commit-publication`). This publishing role is distinct from producing the work and examining it (`rule:practice:commit-writer`).

**Rule (Who writes the commit)** · `rule:practice:commit-writer` The reviewer is someone other than the work's author, writes the message and creates the unsigned commit under the maintainer's Git identity (`def:practice:acceptance-roles`). The author may propose wording and evidence; the reviewer answers for the final account matching the accepted tree, including its limits. A maintainer may also be the author or reviewer, but an author cannot become an independent reviewer by changing roles: without another reviewer, publication waits. The reason is (`arg:practice:commit-accountability`).

**Argument (An explanation independent of intent)** · `arg:practice:commit-accountability` The author's proposal preserves why the work was attempted; the reviewer must explain why the result warrants acceptance (`prin:practice:review-confidence`). Those accounts can differ when a change establishes less than intended or exposes another cause. Writing the final message tests that distinction and gives a later reader an account of the accepted result, rather than a transcript of the attempt (`def:practice:commit-reason`).

**Rule (One significant reason)** · `rule:practice:commit-unit` One commit carries one significant reason, with the documents, code and affected citations needed to make it whole. Small advances toward that reason are not separate commits. Two or three commits illustrates a possible division of large work, neither a minimum nor a maximum: each commit must be independently intelligible and pass the check (`gate:practice:label-check`). This keeps both examination and reversal local (`rule:practice:commit-revert`).

**Convention (A findable subject)** · `conv:practice:commit-subject` Use Conventional Commits form: `type(area): what the change does`, a blank line, then a body. Choose the primary purpose from (`tab:practice:commit-types`), with a concrete verb and object rather than “update” alone. The area names the changed subject: reuse its label area when that is the subject, otherwise use a short domain or component name. It is not a label mint or an owner selector, and needs no new label area (`conv:practice:areas`).

**Table (Commit purposes)** · `tab:practice:commit-types`

|Type|Primary purpose|
|----|---------------|
|docs|Documentary meaning or explanation|
|feat|New implemented capability|
|fix|Correction of implemented behaviour|
|refactor|Implementation structure under the same contract|
|chore|Repository, dependency, tooling or check maintenance|
|revert|Deliberate reversal of an identified change|

**Requirement (A reason that stands alone)** · `req:practice:commit-body` Say what changes from the parent, or what combining the parents changes, why it is warranted, and the evidence or limits needed to judge it (`def:practice:commit-reason`). The body must stand on its merits: no date or name of a person, agent, loop, model, machine, step, review or letter, and nobody's word as the reason. Do not repeat Git's identity or time fields, add tool-attribution trailers or a generated-with line. If the reason cannot be stated without that history, the change is not ready (`gate:practice:commit-publication`).

**Convention (Message layout)** · `conv:practice:commit-layout` Use basic Markdown in the body, one source line per paragraph without manual wrapping, as in (`listing:practice:first-commit`). Footers are optional Conventional Commits metadata, not a second narrative or attribution list. Mark an incompatible exposed-contract change with `!` before the subject's colon or a `BREAKING CHANGE:` footer, and explain the affected callers and required adaptation; ordinary internal edits need neither (`conv:practice:commit-subject`).

**Warning (History without reasons)** · `warn:practice:history-without-reasons` Repeated “update” subjects hide changes in a long list; a body that lists files or says only that checks passed leaves the next reader unable to explain or safely undo the change. The linter does not read commit messages. Read the message against the diff and ask what the parent could not express or do, and why this replacement is justified (`req:practice:commit-body`); a green tree is not that answer (`warn:practice:confidence-substitution`).

**Caveat (Historical label mentions)** · `cav:practice:commit-mentions` A message mentions a label as ``kind:area:name`` in doubled backticks or as ``[OWNER-kind:area:name]``; it mints nothing and no checker resolves the mention (`ntn:practice:label-forms`). Verify the spelling and its defining source when writing it. A later rename does not repair the old message: its label must be read in the recorded tree or imported source commit, using the old-to-new mapping recorded by the rename (`conv:practice:commit-locators`).

**Convention (Locating changes of authority or name)** · `conv:practice:commit-locators` Alongside the reason, include the locators in (`tab:practice:commit-locators`) when those changes occur. An adoption message points to the labelled decision required by (`rule:practice:invariant-adoption`), never supplies adoption by itself. Renewal follows (`alg:practice:registry-renewal`), and a rename follows (`rule:practice:label-stability`); their messages preserve a route for historical mentions (`cav:practice:commit-mentions`).

**Table (Transition locators)** · `tab:practice:commit-locators`

|Change|Locators in the message|
|------|-----------------------|
|Invariant adoption|Invariant label and adoption-decision label|
|Imported registry renewal|Imported owner, old and new full source commit IDs, changed meanings or ownership|
|Label rename|Old and new owner-qualified spellings, reason for the rename|

**Rule (Reversal is another change)** · `rule:practice:commit-revert` Use `revert(area): what is undone` and identify the original full signed public commit ID in the body, not its unsigned precursor (`verif:practice:signed-correspondence`). Explain why reversal is needed now and what remains if it is partial. Restore a coherent tree with its citations and checks, rather than assuming an old patch still fits (`rule:practice:commit-unit`). A reversal appends to history; it does not erase the original reason (`gate:practice:commit-publication`).

**Rule (Linear integration for now)** · `rule:practice:linear-integration` Until the transition in (`dec:practice:merge-transition`), main advances by fast-forwarding an examined, signed sequence without merge commits. Moving work onto a changed main does not carry its earlier examination to the resulting tree; apply (`rule:practice:integration-examination`) before signing. Public main history is never rewritten (`gate:practice:commit-publication`).

**Decision (Merge-only integration at public stability)** · `dec:practice:merge-transition` On the project's public stable release, main changes to merge-only integration, replacing (`rule:practice:linear-integration`). The policy in force at integration applies even to work examined before the release. Integrate with a merge commit, not by rebase, squash or fast-forward; examine and sign the merge under (`rule:practice:integration-examination`) and (`gate:practice:commit-publication`).

**Argument (Sequence now, examined bases later)** · `arg:practice:integration-history` A linear foundation makes the sequence of accepted reasons easy to follow, but moving work to a new base requires another examination (`rule:practice:linear-integration`). A merge preserves the base and tree on which the branch was examined, even when signing replaces its commit identifiers; the combined tree still needs examination. At public stability, preserving those examined bases takes priority over a single sequence (`dec:practice:merge-transition`), without changing the order of documents (`rule:practice:development-order`).

**Rule (Examine the integration result)** · `rule:practice:integration-examination` When the integration base or conflict resolution changes, the reviewer examines the resulting diff, tree and message again and reruns the checks before the maintainer signs. This applies to a rebased sequence now and a merge result later; a mechanically clean operation is not an examination. If main moves again, repeat for the new integration result (`arg:practice:integration-history`), (`alg:practice:change`).

**Verification (Signed correspondence)** · `verif:practice:signed-correspondence` Signing creates a different commit object and identifier. The maintainer checks that its tree and exact message match those examined and that its parents, in order, are the intended signed parents; where signing replaces a parent, check that parent's correspondence too. A mismatch returns to the reviewer; a changed base or resolution requires (`rule:practice:integration-examination`). Later historical references use the signed public ID (`rule:practice:commit-revert`).

**Gate (Publishing history)** · `gate:practice:commit-publication` The maintainer signs only after the reviewer has examined the integration result and written its unsigned commit (`rule:practice:commit-writer`), (`rule:practice:integration-examination`). Verify signed correspondence before integration into main or other publication (`verif:practice:signed-correspondence`); every public commit, including a merge commit, is signed. Follow the active integration policy and its reason (`rule:practice:linear-integration`), (`dec:practice:merge-transition`), (`arg:practice:integration-history`). Public main history is never rewritten: a correction requires another commit (`rule:practice:commit-revert`), not an amended public message. The message still needs the judgement in (`warn:practice:history-without-reasons`).

**Example (The documentary foundation)** · `ex:practice:first-commit` The founding change's primary purpose is documentary meaning, so its type is docs under (`tab:practice:commit-types`), even though checking declarations accompany it. The short message in (`listing:practice:first-commit`) illustrates that reason and layout, not the published message verbatim. Git history holds the exact accepted wording; an example does not replace the reviewer's account (`rule:practice:commit-writer`).

**Listing (Illustrative foundation message)** · `listing:practice:first-commit`

```text
docs(practice): establish the documentary foundation

Elements Oracle has two questions to explain: what chain evidence establishes, and whether published documents agree with supplied values. Development chains belong beside those domains so their shared boundaries can be defined together.

Introduce the purpose and the discipline for keeping reasons reachable before concepts, designs and guides lead to implementation. Label checking makes the statement web inspectable; it establishes label and Markdown conformance, not the truth of the arguments.

No oracle library or development-chain service is implemented or released by this foundation.
```

## Complete the change · `sec:practice:change`

**Decision (Deferred licence text)** · `dec:practice:licence-text` The full code licence text is deferred until before the project's public stable release; LICENSE-CODE gives its address for now (`fact:practice:licences`). This item remains a release responsibility (`def:practice:acceptance-roles`), alongside the integration transition in (`dec:practice:merge-transition`).

**Procedure (Review the change)** · `alg:practice:change` Read the affected rules and identify the evidence boundary. Revise reasons and citations together under (`rule:practice:label-stability`), keep files within (`fact:practice:document-homes`), and examine the complete diff, including licence effects, against (`prin:practice:review-confidence`). The deferred licence text is recorded in (`dec:practice:licence-text`). Check each significant commit under (`gate:practice:label-check`); its reviewer writes the message under (`rule:practice:commit-writer`). Publication waits for (`gate:practice:commit-publication`).

**Procedure (Running the check)** · `alg:practice:label-check` The checker is superloop-lint from the superloop-tools project; `LINTER_BIN --version` reports the running executable's version and provenance. From the repository root, run `LINTER_BIN check --root .` and `LINTER_BIN fmt --check README.md CONTRIBUTING.md`, replacing LINTER_BIN with the path to that executable and including every other changed Markdown path. Each contribution's reviewer runs that gate before writing its commit (`alg:practice:change`). The success condition and manual complements are in (`gate:practice:label-check`).

**Gate (Current label check)** · `gate:practice:label-check` Label changes require clean results from (`alg:practice:label-check`), with the manual paragraph census (`verif:practice:paragraph-census`) and kind examination (`req:practice:kind-review`). The present verification entry checks labels and Markdown only; its limits are (`obs:practice:linter-boundary`).

**Observation (What passes unnoticed)** · `obs:practice:linter-boundary` The linter checks mint/head agreement, kinds, uniqueness, citation resolution and declared ownership. It can still pass a prose paragraph with no environment, an assertion that checks the wrong property, or a false argument with resolving citations. That is why its clean result is evidence about labels, not the confidence sought in (`prin:practice:review-confidence`).

**Verification (Paragraph census)** · `verif:practice:paragraph-census` Count prose blocks under (`def:practice:prose-paragraph`) against non-structural paragraph mints; the counts must agree. Count structural mints separately by title, division and display family (`conv:practice:display-kinds`). A bare display head and its data add no prose paragraph; its introduction and any resumed prose do. Check each display's own mint and introduction, then examine kinds and citations (`req:practice:kind-review`). This covers omissions the linter allows (`obs:practice:linter-boundary`).

**Convention (Source lines)** · `conv:practice:prose-form` Keep each Markdown paragraph, list item and table row on one source line, so the unit being changed is also the unit being read (`def:practice:prose-paragraph`).
