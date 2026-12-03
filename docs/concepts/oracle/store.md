# Accumulated answers at movements · `guide:oraclestore:concept`

## A value at a place on a branch · `sec:oraclestore:versions`

**Definition (One forest per scope)** · `def:oraclestore:forest` Under one scope, each qualifying issuance starts a tree of marker movements. Every movement after issuance has one predecessor; together the trees form a forest (`def:oraclegraph:scope`), (`cex:oraclegraph:roots`). A movement is named by its raw transaction identity, so a scope and a movement identify the path back to its issuance. A forest may be evaluated before any epoch uses it.

**Caveat (Equal public Origins)** · `cav:oraclestore:origin-name` Equal Origin bytes do not identify an issuance root because the public model erases movement identity, so two roots cannot be merged merely because their documents match (`def:oraclestore:forest`), (`def:oraclelaw:model`).

**Proposal (Versions of accumulated entries)** · `proposal:oraclestore:versions` Store explicit keys and whole accumulated values by scope and movement, inherit the last introduction on the selected ancestor path, and represent logical removal by a newer tombstone (`def:oraclesummary:state`), (`def:oraclestore:forest`).

**Definition (Semantic keys)** · `def:oraclestore:keys` Gross is keyed by burn name, Token by raw asset identifier, Gap by asset and missing handle, Window by canonical set-list identity, KeySet by public name, and Movement by transaction identity. These explicit keys and their accumulated values, including gap neighbours, belong to the canonical semantic records (`proposal:oraclestore:versions`).

**Table (Accumulated values and users)** · `tab:oraclestore:values`

|Kind|Key within scope|Accumulated value|Reader|
|----|----------------|-----------------|------|
|Gross|Burn name|Exact nonnegative integer|Producer and amount lookup|
|Token|Raw asset identifier|Origin, F certificate, current window, gap endpoints|Producer and token lookup|
|Gap|Asset and missing handle|Named neighbours and pending window|Producer|
|Window|Canonical set-list identity|Immutable bounded parts|Producer and publication delivery|
|KeySet|Public name|Immutable document bytes|Preparation and delivery|
|Movement|Transaction identity|Parent and digest, boundary, word, publication positions/names, completion|Navigation, guard and audit|

**Proposal (Update named gap links)** · `proposal:oraclestore:gaps` Closing a gap changes its neighbours and pending-window reference, writes its logical removal and updates the token's endpoints when needed, without renumbering later gaps or copying an entire path (`lem:oraclesummary:collapse`), (`def:oraclestore:keys`).

**Corollary (Every completed movement remains answerable)** · `cor:oraclestore:history` Ancestor versions reconstruct exactly S at every completed movement, so point answers, supplied-key lists and resumption need no graph replay (`proposal:oraclestore:versions`). This is the retained information's sufficiency; serving it as established also requires custody and an unstopped scope (`assum:oraclestore:custody`), (`proposal:oraclestore:reliance-stop`).

**Proof (Inherit or replace)** · `pf:oraclestore:history` At each movement a key either inherits its one ancestor value or takes its new value, including a tombstone; induction gives S and leaves earlier and sibling versions untouched (`proposal:oraclestore:versions`).

**Decision (Established rows remain)** · `dec:oraclestore:no-deletion` Established versions are never deleted by the program, so an earlier answer and the evidence of what was published remain available for examination even after a branch is left. Recomputation after loss is recovery, not authority to erase that history (`cor:oraclestore:history`).

**Invariant (Established history remains)** · `inv:oraclestore:retained-history` Established oracle versions and their publication identities are retained without program deletion, overwrite or restamping. Later facts append on their branch, including logical removals as newer tombstones, leaving earlier and sibling versions intact (`proposal:oraclestore:versions`), (`pf:oraclestore:history`), (`dec:oraclestore:no-deletion`). Retention preserves the basis of earlier answers and costs retained history; it grants no permission to serve a stopped scope (`cav:oraclestore:stop-basis`). This is no promise against physical loss, and discardable memos and unestablished staging keep their separate rules (`cav:oraclestore:loss`), (`conv:oraclestore:work-records`). Adoption is recorded in (`dec:oraclestore:retained-history-adoption`).

**Decision (Adopt established history remains)** · `dec:oraclestore:retained-history-adoption` The repository owner adopts (`inv:oraclestore:retained-history`) as a property every implementation must preserve, with its stated premises and limits, under (`rule:practice:invariant-adoption`).

**Ansatz (Retain the graph as the projection)** · `ansatz:oraclestore:graph` Retaining reach rows, elementary settled positive paths and a monolithic movement document would add writes and consistency obligations. The summary update asks none of the questions those representations would serve, so this projection keeps the sufficient facts instead (`pf:oraclesummary:membership`).

**Requirement (Durable expensive memos)** · `req:oraclestore:memos` Retain reusable classification or exclusion results where cold repetition would cause the quadratic construction, keyed by scope, subject, dependencies and applicable premises, separately from canonical semantic changes (`cex:oraclesummary:cold`).

**Convention (Discardable work records)** · `conv:oraclestore:work-records` A memo is not an established version and may be dropped at the cost of recomputation. An identical restart reuses compatible staging; abandoned staging remains invisible. Different records at one canonical staging identity are a conflict, not a choice to discard the inconvenient attempt (`req:oraclestore:memos`), (`req:oraclestore:exact`). Once audit identifies the defective attempt, admitted recovery may discard that unestablished staging and begin it again; this grants no authority to alter established versions (`open:composition:recovery`).

**Caveat (A memo is not nonmembership)** · `cav:oraclestore:memos` A negative memo can shorten candidate settlement only after applicability is checked, and cannot answer absence from the public token domain or supply a missing premise on another branch (`req:oraclestore:memos`).

## Complete changes, then expose them · `sec:oraclestore:completion`

**Definition (Canonical logical changes)** · `def:oraclestore:delta` The delta contains a record exactly where the final visible value differs from its parent's visible value, treating a tombstone and a never-written key as the same absence; temporary changes restored before completion write nothing. Required logical object/publication associations and named gap links follow the fixed recipe, independently of physical first insertion, batches or proof work (`proposal:oraclestore:versions`), (`lem:oraclesummary:ancestors`).

**Proposition (Deterministic records and digest)** · `prop:oraclestore:determinism` Fixed scope, parent and movement ancestry determine one S, one canonical logical delta and one parent-linked digest, regardless of caches, packing or discovery order (`def:oraclestore:delta`), (`lem:oraclesummary:ancestors`).

**Proof (Canonicalize meaning rather than work)** · `pf:oraclestore:determinism` Apply the fixed summary rules, compare final values with the parent, order changed keys and references by the fixed recipe and hash their complete framing with the parent's digest; equal set bytes use equal names without selecting a producer representative (`def:oraclestore:delta`).

**Invariant (Same subject, same records)** · `inv:oraclestore:same-records` Equal scope and movement ancestry give equal state, canonical logical records and parent-linked digest. Implementations preserve the fixed semantic recipes and ordering in (`def:oraclestore:delta`), (`def:oraclestore:ordinal`) and (`prop:oraclestore:determinism`), regardless of discovery order, batching or caches. The argument is (`pf:oraclestore:determinism`): canonicalize the final meaning, not physical insertion history. This does not equate different scopes, sibling ancestry, evidence transcripts or physical layouts; changed recipes require the scope change in (`rule:composition:versions`). Adoption is recorded in (`dec:oraclestore:same-records-adoption`).

**Decision (Adopt same subject, same records)** · `dec:oraclestore:same-records-adoption` The repository owner adopts (`inv:oraclestore:same-records`) as a property every implementation must preserve, with its stated premises and limits, under (`rule:practice:invariant-adoption`).

**Counterexample (Physical first insertions)** · `cex:oraclestore:physical` If one sibling already stored a shared KeySet, omitting that object's logical association from another sibling's delta changes the latter's digest merely because it was evaluated second (`def:oraclestore:delta`).

**Definition (Logical ordinal)** · `def:oraclestore:ordinal` A record's ordinal is its rank in the recipe's canonical order of the final delta, not its arrival number; this order must be determined before ranks are staged, by ordered enumeration or bounded external sorting where needed. A restart reproduces the same associations at the same ranks (`def:oraclestore:delta`).

**Proposal (Staging and exact completion)** · `proposal:oraclestore:completion` Stage bounded idempotent records under scope, movement and logical ordinal, then complete exactly [0,n) with its counts, lengths and associations. The completed header binds scope, movement, parent and parent digest, marker word and boundary, recipe, and each publication's position, name and established length (`def:oraclestore:ordinal`). The producer fixes the name and length from complete canonical bytes before completion. Each Entry also names its predecessor (`def:oracledocs:entry`).

**Caveat (The digest is a claim for audit)** · `cav:oraclestore:digest-claim` The producer supplies the digest of the canonical records for later audit; store completion establishes the parent, exact extent and records with their associations, not that the store recomputed the digest. This charges no additional hash walk to the adapter and does not relieve the producer of computing the names and digest it claims (`proposal:oraclestore:completion`), (`prop:oraclestore:determinism`).

**Requirement (Small finalization has prior evidence)** · `req:oraclestore:exact` Bounded validation establishes every unique in-range ordinal, exact association and complete query cover before atomic finalization; retries compare complete logical values, not just a count or digest. A changed value at the same staging identity stops that attempt for audit, including after an interruption (`proposal:oraclestore:completion`).

**Counterexample (Equal count, different subject)** · `cex:oraclestore:extent` Equal payloads assigned to different token keys change answers despite equal counts, and a late ordinal n must not enlarge completed [0,n) (`req:oraclestore:exact`).

**Postcondition (Only established changes are visible)** · `postc:oraclestore:visible` Completion exposes exactly its validated extent and only then advances the selected model view; abandoned staging and preparation failure expose no partial movement (`req:oraclestore:exact`), (`[PEERNETWORK-inv:storage:evaluator-publication]`).

**Invariant (Only complete movements answer)** · `inv:oraclestore:complete-movements` Only a completely established movement may supply its projected answers: partial writes remain invisible behind one exact completion. Validation covers the exact extent, keys, values and associations before publication, and completion exposes only that extent (`req:oraclestore:exact`), (`proposal:oraclestore:completion`), (`postc:oraclestore:visible`). Hiding partial writes from other readers relies on the consumer's admission of bounded staging and completion; this invariant does not promise that admission (`open:composition:adapter`). Equal counts alone cannot establish equal subjects (`cex:oraclestore:extent`); uncertain completion suspends publication until resolved (`proto:oraclestore:uncertain`). This does not turn a header into full content, or a marker-error receipt into successful state (`cav:oraclestore:partial`), (`def:oracleanswers:error-receipt`). Adoption is recorded in (`dec:oraclestore:complete-movements-adoption`).

**Decision (Adopt only complete movements answer)** · `dec:oraclestore:complete-movements-adoption` The repository owner adopts (`inv:oraclestore:complete-movements`) as a property every implementation must preserve, with its stated premises and limits, under (`rule:practice:invariant-adoption`).

**Protocol (Uncertain completion and hand-over)** · `proto:oraclestore:uncertain` Suspend publication on unknown completion until identical serialized resolution (`postc:oraclestore:visible`). Before custody changes, stop admission, cancel and drain uses, acknowledge quiescence and close. Reopen and select a complete version before exposing answers; a restored backup also meets (`dec:composition:recovery`).

**Caveat (An absent readback settles no race)** · `cav:oraclestore:absence-readback` Not finding a completion does not prove that an outstanding writer cannot complete it; only classified quiescence or identical resolution settles that uncertainty (`proto:oraclestore:uncertain`).

## Custody and a contradicted premise · `sec:oraclestore:custody`

**Assumption (Custody for unaudited reuse)** · `assum:oraclestore:custody` Reuse without recomputation relies on admitted trusted-service custody of correctly established values; a digest by itself authenticates neither their truth nor the service history (`[PEERNETWORK-inv:storage:evaluator-publication]`).

**Warning (A silent restore is outside the premise)** · `warn:oraclestore:restore` An unannounced restore or foreign writer can leave consistent false or stale data undetected here; only external custody evidence or comparison with an independent evaluation can expose it (`assum:oraclestore:custody`). Reopening alone is therefore not the check required of a restored backup by (`dec:composition:recovery`).

**Verification (Audit from chain evidence)** · `verif:oraclestore:audit` Re-evaluation compares S's canonical changes, public bytes and digest, not a proof transcript, and a single-movement audit requires a correct audited or explicitly trusted predecessor (`prop:oraclestore:determinism`), (`cond:oraclesummary:predecessor`).

**Proposal (Durable stop of affected reliance)** · `proposal:oraclestore:reliance-stop` Use a whole-scope stop, addressed by scope and carrying the named premise and contradiction evidence, outside every movement's completed extent. The driver stops completing movements of that scope, withholds its own answers and submits the stop through the consumer's adapter (`rule:oraclesummary:contradiction`). Acknowledgement makes it effective for every subsequently admitted lookup, publication delivery and result guard, including answers about movements completed meanwhile or by another driver. The store need not exclude completions while the write is pending. If the store cannot take the write, the stop is not in force: the driver retries the same bytes, but readers who still reach the store are not stopped. Every answer's stop check returns the named inability for an acknowledged stop; an unavailable check also gives inability. The immutable stop record is never deleted. This costs a scope point lookup on each served question. Joint stop and guard semantics are admitted as design (`[PEERNETWORK-proto:storage:oracle-result-guard]`); concrete adapter and keyed-result enablement still require the consumer's conformance and library admission (`open:composition:adapter`), (`open:composition:guard`).

**Justification (Stop the scope before narrowing the boundary)** · `just:oraclestore:scope-stop` A whole-scope stop can withhold an answer that did not use the false premise, but it cannot miss an affected descendant through a late or misclassified boundary. It needs one point question rather than an ancestry test on every reader request (`proposal:oraclestore:reliance-stop`). A later movement-bounded admission could preserve unaffected answers, provided its boundary is proved no later than first dependence and every reader can establish applicability; that extra proof and query are not needed for this first form.

**Caveat (A stop stops answers, not retained results)** · `cav:oraclestore:stop-basis` A stop records later knowledge about trust outside the ancestry-determined digest (`prop:oraclestore:determinism`). It withholds new answers after acknowledgement and unsays no retained result (`recall:oracleanswers:retained`). Between detection and acknowledgement, direct readers can still obtain answers. Its effect begins at acknowledgement, not retrospectively at discovery (`proposal:oraclestore:reliance-stop`).

**Protocol (Making a contradiction durable)** · `proto:oraclestore:stop-write` Route an audit's contradiction through the driver and obtain the stop acknowledgement before the audit reports completion. An uncertain write is retried with identical bytes while that driver withholds its answers and further completions (`proposal:oraclestore:reliance-stop`), (`proto:oraclestore:uncertain`). A crash before any durable write leaves no stored warning: resuming the interrupted evaluation encounters its contradiction again, whereas an interrupted audit must be resumed rather than treated as having reported a clean result. Replacing the driver does not settle its outstanding write; another driver's completions do not escape an acknowledged whole-scope stop.

**Gate (Repair before further reliance)** · `gate:oraclestore:repair` Changed interpretation, premise meaning or record recipe rebuilds under its genuinely new scope; renewed evidence alone creates no new scope and cannot overwrite a conflicting established value. A stopped scope remains stopped until a recovery is explicitly admitted; successful recomputation alone is no release of its stop (`verif:oraclestore:audit`), (`proposal:oraclestore:reliance-stop`). Any admitted recovery preserves old rows, stop evidence and delivered names, while recovery of defective unestablished staging follows its separate rule (`dec:oraclestore:no-deletion`), (`conv:oraclestore:work-records`), (`def:oraclegraph:scope`).

## Questions, not a storage implementation · `sec:oraclestore:questions`

**Requirement (Reader question)** · `req:oraclestore:lookup` At one completed movement, answer each supplied sorted token asset identifier with requested amount/key coordinates or established nonmembership in bounded pages, without requiring enumeration of other tokens or history. The applicable reliance-stop check is part of this answer (`cor:oraclestore:history`), (`proposal:oraclestore:reliance-stop`).

**Condition (When absence is warranted)** · `cond:oraclestore:absence` A negative answer requires the complete applicable version and query cover; a tombstone on that path establishes absence from its movement onwards and ends the search, while a sibling's tombstone hides nothing. An unknown version, unavailable bytes, applicable stop or unsupported interpretation is inability (`req:oraclestore:lookup`).

**Requirement (Producer questions)** · `req:oraclestore:producer-questions` The producer asks point questions for totals, tokens and named gaps, then follows named gap neighbours and object pieces; bounded movement changes and completed navigation serve reconstruction. It asks for no waiter-prefix scan, reverse frontier index or old-reach membership (`def:oraclestore:keys`), (`alg:oraclesummary:point-gaps`), (`thm:oraclesummary:advance`).

**Ansatz (Reverse indexes for closing gaps)** · `ansatz:oraclestore:reverse-indexes` A whole waiter list copies lengths 1 through n when tokens sharing a gap are discovered separately, and a segmented list or reverse frontier adds maintenance and completeness obligations. The visible unit already supplies the two point keys, so neither index is kept (`pf:oraclesummary:point-gaps`).

**Caveat (A small question can name a large answer)** · `cav:oraclestore:query-cost` One token can require many KeySets and a branch index can need many probes, so cost is the storage adapter's path-confined lookup plus requested bytes, not a constant or a depth-independent promise (`req:oraclestore:lookup`).

**Counterexample (Filter after a global seek)** · `cex:oraclestore:siblings` Arbitrarily many newer sibling values defeat a depth seek followed by ancestry filtering, while one-record segments can require one probe per ancestor; the store must expose its actual index cost (`cav:oraclestore:query-cost`).

**Requirement (Bounded progress and coverage)** · `req:oraclestore:pages` Each read reports what it inspected and delivered. It can continue the same question where it stopped and preserves the coverage already completed (`req:oraclestore:lookup`). It distinguishes a fixed size bound from an allowance this call has spent, returns a nonempty page whenever something fits before reporting exhaustion, and never rescans all parents to resume.

**Caveat (Partial evidence is not an empty result)** · `cav:oraclestore:partial` A header returned without content, an unfinished object and a failed read establish neither full bytes nor absence; a known empty completed page differs from allowance exhaustion where nothing fits and completion is unknown (`req:oraclestore:pages`).

**Explanation (The operation boundary changes grain)** · `expl:oraclestore:port` Append is staging followed by exact completion. Exact returns the completed header; children and scopes navigate completed subjects; a path page returns bounded headers and changes, including publication positions, names and lengths (`proposal:oraclestore:completion`). The consumer's designed, unbuilt piece serves bounded stored bytes under (`cond:oraclestore:piece`). Regeneration belongs to the oracle's delivery operation, not to piece (`alg:oracleanswers:delivery`).

**Condition (Piece reads an established stored object)** · `cond:oraclestore:piece` Piece can serve Origin and Entry, as it can KeySet, only when their bytes are stored and its address identifies both the completed movement and the name bound by that movement's header, with the length established (`proposal:oraclestore:completion`). A name alone cannot address an object through another movement or expose staging. The established length distinguishes a range beyond the end from an absent object, and an absent object at a completed movement from an unavailable movement (`cav:oraclestore:partial`). The store compares bytes with bytes; it does not verify that those bytes have the supplied document name. Producer and recipient perform that check, and an equal retry still compares complete bytes (`req:oraclestore:exact`), (`alg:oracleanswers:delivery`).

## Work and retained growth · `sec:oraclestore:cost`

**Recall (Transactions and the facts they introduce)** · `recall:oraclestore:capacity` The common planning floor counts transactions arriving on the chain (`req:chainops:scale`). One transaction can introduce a qualified handle, several token-unit outputs, qualifying burn outputs and declarations, and can be a marker movement (`recall:oraclesummary:paths`), (`def:oraclesummary:totals`), (`recall:oraclesummary:declarations`), (`def:oraclelaw:movements`). The oracle counts these facts by their native identities, so repeat delivery introduces no new fact. Changed semantic keys, canonical records, object bytes and physical index writes are further quantities, not synonyms for transactions (`def:oraclestore:delta`).

**Calculation (Cadence changes the burst)** · `calc:oraclestore:cadence` A workload of 10⁹ transactions in a 365-day year averages 31.71/s. If all enter the marker's reach, daily, hourly or minute marker cadence gives 365, 8,760 or 525,600 movements importing an average of about 2,739,726, 114,155 or 1,903 transactions respectively; one movement per transaction gives one on average (`recall:oraclestore:capacity`). These averages are not bounds on joins. Output and declaration populations must be stated separately to derive record counts.

**Corollary (One final value per changed key)** · `cor:oraclestore:write-count` The canonical delta writes each changed logical key once and writes no unchanged key, regardless of how many temporary updates produced it (`def:oraclestore:delta`).

**Conjecture (Cost of the demand projection)** · `conj:oraclestore:cost` Subquadratic forward evaluation needs persistent applicable memos, incidence charging and bounded index amplification, with cold repeats, forks, deliveries and repeated questions counted separately; no such work bound implies a latency promise (`arg:oraclesummary:incidences`), (`req:oraclestore:memos`).

**Open Question (Records per movement)** · `open:oraclestore:record-range` The oracle domain owes the consumer counts of changed keys, canonical records and object bytes for admitted workload mixtures before storage forecasts. One declaration can change many tokens' windows, and a late join can close many gaps. The consumer owns physical amplification; an annual transaction average bounds neither a movement's records nor that amplification (`recall:oraclestore:capacity`), (`cor:oraclestore:write-count`), (`arg:oraclesummary:incidences`).

**Counterexample (Full reload per question)** · `cex:oraclestore:reload` Loading growing complete states before every epoch or at a fixed restart rate sums linear histories to quadratic work; demand loading removes that compulsory traversal but cannot make repeated cold evidence work free (`bound:oraclesummary:state`).

**Caveat (Loss and reconstruction)** · `cav:oraclestore:loss` A lost projection can be recomputed from surviving selection and evidence, but that cannot reconstruct off-chain operands, unpublished signatures or acknowledged consumer results (`prop:oraclestore:determinism`).
