# Answers and independent reading · `guide:oracleanswers:concept`

## Establishing a movement · `sec:oracleanswers:establishment`

**Judgment (Establishing a movement)** · `judg:oracleanswers:establishment` Establishment returns a valid completed movement or the first marker error with its failed requirement set. It can instead return Empty with its basis, NoMovement for an included target off the marker path, or Unable with named needs (`cor:oraclesummary:establish`), (`req:oraclebridge:realization`). Allocation failure panics without an answer under (`req:composition:limits`). These outcomes keep an established negative answer distinct from a missing basis for answering.

**Recall (Marker requirements)** · `recall:oracleanswers:markers` Apply the complete marker predicate, reporting the first failing movement and its failed set rather than a vector through that movement (`rule:oraclelaw:marker`), (`def:oraclelaw:error`).

**Procedure (Report the first failure)** · `alg:oracleanswers:markers` Follow issuance-path order. Check candidate count before candidate family, and candidate family before word. At the first failing movement report all applicable failed requirements; leave earlier completed versions intact (`recall:oracleanswers:markers`).

**Definition (Error receipt apart from state)** · `def:oracleanswers:error-receipt` An optional retained error receipt identifies its scope, first failure and failed set with the preceding valid boundary; it is neither S nor a resumable successful movement (`recall:oracleanswers:markers`), (`rule:oraclelaw:error-scope`).

**Proposition (Total routed evaluation)** · `prop:oracleanswers:totality` With target inclusion, true supported premises, all inspected bytes and successful allocation of the required memory, finite candidate settlement and marker checks give a definite routed answer rather than Unable (`prop:oraclesummary:totality`), (`alg:oracleanswers:markers`). Allocation failure gives no routed answer (`req:composition:limits`).

**Proof (Finite checks, distinguished outcomes)** · `pf:oracleanswers:totality` Candidate induction settles each candidate, and finite marker-path order either reaches the target or finds its first failure (`prop:oraclesummary:totality`), (`recall:oracleanswers:markers`). The projection is Empty when the marker asset equals the lineage asset or burn asset, or when it was not issued as a token on the branch (`def:oraclelaw:projection`). Argument equality needs no history search; an authenticated ineligible issuance can settle its own failure of recognition. Proving that an issuance is absent requires a complete search. An included target off this marker path gives NoMovement, which says nothing about another target.

**Caveat (Route, absence and latestness)** · `cav:oracleanswers:route-limit` Empty for an unissued marker and latestness through a block require the separate scan, and NoMovement from a route proves neither; after restart an unretained outcome must be established again (`alg:oraclegraph:place`), (`cav:oraclebridge:route`).

## Two routes to the comparison's values · `sec:oracleanswers:routes`

**Definition (Token coordinates and consumer authors)** · `def:oracleanswers:token-key` A projection key names a token by its raw asset identifier, and its gross amount is the exact cumulative qualifying burn; the actor's identity is defined by its unique author token, while the consumer's Actor document names that actor by opening to its asset under the consumer's naming rule. The document name and raw asset coordinate are compared, not treated as one interchangeable name (`cond:oracleread:naming`).

**Judgment (Answers at a completed movement)** · `judg:oracleanswers:lookup` Lookup names a completed movement and the supplied token coordinates. It returns their values or warranted nonmembership, otherwise inability (`req:oraclestore:lookup`), (`cond:oraclestore:absence`). A block place alone does not select a stored version (`def:oracleanswers:token-key`), (`alg:oraclegraph:place`).

**Precondition (A trusted keyed basis)** · `pre:oracleanswers:basis` The keyed route requires admitted custody and the consumer's guard over the completed movement, exact requested answers and absences, comparison and interpretation, and every publication position and name used (`assum:oraclestore:custody`), (`[PEERNETWORK-inv:storage:atomicity]`). The guard's observation of the whole scope's acknowledged stop status is admitted as design (`[PEERNETWORK-proto:storage:oracle-result-guard]`). Concrete keyed-result enablement still requires the consumer's conformance and library admission; semantic admission alone supplies no running guarantee (`proposal:oraclestore:reliance-stop`), (`open:composition:guard`).

**Invariant (Answers retain their grounds)** · `inv:oracleanswers:grounds` Every answer retains its evidence coverage and the assumed or established basis of each premise of its use; stored answers are served only under the admitted consumer guard. The basis in (`pre:oracleanswers:basis`), the place in (`rule:oraclegraph:reliance`) and the premise account in (`req:oraclepremise:reliance`) prevent a cache value from acquiring authority merely by being present. This constrains lookup, delivery and retained comparisons (`judg:oracleanswers:lookup`), (`alg:oracleanswers:delivery`), (`recall:oracleanswers:retained`); it preserves a result's recorded basis without proving its assumptions or promising availability. Guard and stop admission remain required by (`open:composition:guard`). Adoption is recorded in (`dec:oracleanswers:grounds-adoption`).

**Decision (Adopt answers retain their grounds)** · `dec:oracleanswers:grounds-adoption` The repository owner adopts (`inv:oracleanswers:grounds`) as a property every implementation must preserve, with its stated premises and limits, under (`rule:practice:invariant-adoption`).

**Definition (Independent fold state)** · `def:oracleanswers:state` Folding Origin and Entries gives the supplied prefix's token domain, gross amounts and KeySet-name lists without chain objects, a store or evaluation algorithms (`def:oracledocs:origin`), (`def:oracledocs:entry`).

**Definition (Complete transition)** · `def:oracleanswers:fold` A fold transition initializes complete new rows, adds positive increments to old-token amounts and replaces each changed list of set names as a whole. Rows not named by a change retain their values (`def:oracleanswers:state`). This operation describes the public prefix without reopening the chain evidence that produced it.

**Requirement (No partially advanced fold)** · `req:oracleanswers:atomic-fold` Check predecessor, new/old domains, order, disjointness and canonical changes before exposing the new fold state (`def:oracleanswers:fold`). Require a nonempty Origin domain, positive listed increments and each listed replacement to differ from the old list (`def:oracledocs:origin`). An Entry may have all three change lists empty, because every later valid movement extends the vector by an entry; its nonzero word still advances the prefix (`def:oracledocs:entry`), (`cor:oraclelaw:prefix`).

**Counterexample (Equal unions are not equal rows)** · `cex:oracleanswers:grouping` Different sorted lists of KeySet names can have equal declared-word unions but still require a whole-list replacement, so expanding and comparing unions loses the chosen document meaning (`def:oracleanswers:fold`).

**Precondition (Exact named subjects)** · `pre:oracleanswers:subjects` Public-prefix preparation requires all distinct sets named by its selected documents, while keyed preparation requires the complete sets of its requested coordinates; either whole preparation is unable when a required set is missing (`recall:oracledocs:association`), (`judg:oracleanswers:lookup`).

**Example (One answer does not finish preparation)** · `ex:oracleanswers:missing-set` A local set containing the queried word does not finish preparation while another set named by the requested row or selected public prefix is missing (`pre:oracleanswers:subjects`).

## Four comparisons over supplied values · `sec:oracleanswers:comparisons`

**Recall (The supplied symbols)** · `recall:oracleanswers:subjects` T is the selected token domain, G and K its mappings, Q the epoch's supplied acts and A the entering act-identity catalogue; the reader compares these values, not the truth of that catalogue (`recall:oracleread:operands`).

**Precondition (Operands from the associated subjects)** · `pre:oracleanswers:operands` The advertised comparisons apply to operands extracted from the exact associated consumer Docs under its admission rule, not substituted instances or defaults (`recall:oracleread:operands`).

**Definition (Plain role values)** · `def:oracleanswers:roles` Root and commitment words, author names and asset identifiers, frame integers and gross amounts, and per-act sets of opaque words and KeySet names have distinct form-checked roles that establish no extraction history (`pre:oracleanswers:operands`). A consumer's set for an act is a supplied operand, not a KeySet publication or a new witness field (`recall:oracleread:operands`).

**Definition (Carried and proposed preparation)** · `def:oracleanswers:preparation` Carried reading uses entry i's mappings and entry i+1's word, while proposed reading uses a proposed next word and constructs no Entry (`def:oracleread:position`). After carriage, missing entry i+1 gives NoReading, never a fallback to proposed preparation.

**Counterexample (The wrong position has good bits)** · `cex:oracleanswers:position` Substituting entry i's word for the carried next word tests another commitment even when every wrapper is valid; exchanging the two operands of one equality is not that error (`def:oracleanswers:preparation`).

**Recall (Order)** · `recall:oracleanswers:order` The selected word is the comparison operand for (`cond:oracleread:order`); preparation must supply the correct position (`def:oracleanswers:preparation`).

**Recall (Frame)** · `recall:oracleanswers:frame` The plain amount and opening roles supply the exact equality of written amounts in (`cond:oracleread:frame`), without deciding the frame's domain (`def:oracleanswers:roles`).

**Recall (Authority)** · `recall:oracleanswers:authority` Membership preparation uses the asset a to which the act's recorded author opens, requires that asset in T, and tests whether any word in the consumer's set for that act belongs to K(a) (`cond:oracleread:authority`). It opens no key, computes no key digest and supplies no signature verdict. The consumer's extraction supplies the document-opening basis of a positive use; a failed membership test excludes only the listed words from that K(a) (`cav:oracleread:supplied-set`).

**Recall (Naming)** · `recall:oracleanswers:naming` The supplied author openings are the subjects of (`cond:oracleread:naming`); their extraction remains a consumer obligation (`pre:oracleanswers:operands`).

**Requirement (Single-valued author openings)** · `req:oracleanswers:author-function` Equal repeated openings coalesce, but conflicting assets for one author refuse before input order can affect any comparison (`def:oracleanswers:roles`).

**Example (Two authors and one new act)** · `ex:oracleanswers:four` Let x and y open to distinct recognized assets with gross amounts seven and nine, and let the frame carry those amounts. Let A contain one act by x and Q contain that act plus one by y; the supplied set for the new act contains d and e, with e, but not d, in K(a), where a is the asset y opens to. If the next word equals the nonzero root, all four comparisons hold (`recall:oracleanswers:order`), (`recall:oracleanswers:frame`), (`recall:oracleanswers:authority`), (`recall:oracleanswers:naming`). Repeating e or reversing the supplied order changes nothing. Changing nine to eight fails Frame alone; supplying {d} or an empty set fails Authority alone. Omitting the set or y's required Actor document refuses the request before a verdict (`recall:oracleread:operands`).

**Judgment (Comparison outcomes)** · `judg:oracleanswers:outcomes` Complete comparisons return Holds or Fails. Absent vector coordinates give NoReading; missing required evidence gives Unable, and malformed or incomplete operands give Refused under (`recall:oracleread:operands`). A supplied empty per-act set is not missing evidence and fails Authority for that act (`cond:oracleread:authority`). A skipped check remains NotEvaluated (`def:oracleanswers:preparation`). These outcomes describe different stages of answering, not additional truth values of the four comparisons.

## Cost and the boundary of the answer · `sec:oracleanswers:limits`

**Algorithm (Membership without a union)** · `alg:oracleanswers:membership` Index declared-word-to-KeySet incidence, memoize distinct row-version/word questions and intersect the shorter lists without materializing token word unions (`def:oracledocs:key-set`). For each act, test words from its supplied set against the row selected by its recorded author's opening; any match suffices. Order and duplicates do not change the result. The algorithmic cost includes the supplied-operand scan even when membership queries are memoized (`cond:oracleread:authority`), (`bound:oracleanswers:membership`), (`req:composition:iteration`).

**Bound (The reading's own inputs)** · `bound:oracleanswers:membership` For R row/KeySet incidences, L word/KeySet incidences and Q distinct row-version/word queries, Cauchy–Schwarz bounds the sum of min(r,l) by √(QRL), apart from ordered lookup (`alg:oracleanswers:membership`). Per-act sets add their supplied-word scan and per-act existential aggregation; duplicate queries reuse the memo. These are reading inputs, not a chain-byte allowance.

**Caveat (No epoch closure or chain verdict)** · `cav:oracleanswers:meaning` Holds proves neither extraction, the consumer's closure of an epoch, chain provenance, latestness nor finality, and Fails can expose bad supplied operands rather than an invalid chain model (`pre:oracleanswers:operands`).

**Caveat (Independence has a boundary)** · `cav:oracleanswers:shared-types` Reading shares no evaluation working algorithms but shares type codecs and naming, so independent vectors and decoding checks are needed to reveal common representation defects (`mot:domains:separation`).

**Special case (The token domain at issuance)** · `spcase:oracleanswers:origin` Origin's zero word permits every recognized token, including μ and destroyed tokens, with nonzero burns or empty keys; it says nothing about an epoch's entering state (`def:oracledocs:origin`), (`def:oraclelaw:model`), (`def:oraclelaw:tokens`).

**Calculation (An Origin with ten million rows)** · `calc:oracleanswers:origin-size` In the selected Origin family `org.peer-network.test.oracle.origin-sets` at stamp [0,0,0], the 40-byte namespace gives an envelope of 1 map-head byte + 3 key bytes + 2 text-head bytes + 40 namespace bytes + 4 version-array bytes = 50 bytes (`[PEERNETWORK-def:identity:oracle-prefix-wire]`). A one-byte body head and 34-byte word add 35, giving 85 fixed bytes. Ten million rows need a five-byte array head. Each zero-gross empty-set row costs one byte for its array, 34 for its asset, two for its zero amount and one for the empty list: 38 bytes (`spcase:oracleanswers:origin`), (`conv:oracledocs:order`). The total is 85+5+10⁷×38 = 380,000,090 bytes. This is the size of that form, not publication admission or a reason to exclude either reading route (`open:oracledocs:records`), (`dec:domains:publications`).

**Caveat (A digest is not a point proof)** · `cav:oracleanswers:digest` A movement digest supports streamed audit comparison but authenticates no individual answer by itself; a state root with proofs would bind answers to a trusted root, still not prove their chain truth (`prop:oraclestore:determinism`).

**Procedure (Deliver the bound publication)** · `alg:oracleanswers:delivery` Obtain the publication position, name and established length from the completed header, subject to admitted scope-stop checking (`proposal:oraclestore:completion`). For stored bytes, address piece by the completed movement and that name under (`cond:oraclestore:piece`). Otherwise the oracle's delivery operation uses the scope's encoder over retained versions; piece produces nothing (`cor:oraclestore:history`). The producer and recipient each hash the complete canonical bytes against the fixed name and check the established length. A mismatch never replaces the name in an old result. If neither stored bytes nor the encoder is available, delivery is unable and that old identity remains unchanged (`cond:composition:old-publications`), (`dec:domains:publications`).

**Recall (Retained comparisons keep their basis)** · `recall:oracleanswers:retained` A retained result keeps the selection and names against which its values were compared. Continuing on another branch does not replay its admission, and a later scope stop does not unsay it (`[PEERNETWORK-amend:storage:tree-branches]`), (`[PEERNETWORK-inv:storage:atomicity]`). A new request must meet the applicable stop and basis checks even when it asks for the same coordinates (`pre:oracleanswers:basis`), (`cav:oraclestore:stop-basis`).
