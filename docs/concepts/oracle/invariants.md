# Adopted invariants and their checks · `guide:oinv:concept`

**Preamble (An index, not another definition)** · `pref:oinv:scope` This index gathers the sixteen adopted properties listed in (`obs:practice:current-invariants`), beginning with the shared chain and description without authority, then evidence and answers, retained state, supplied-value reading and mutation resources. Each defining invariant stays in its own concept with its premises and adoption; the recalls below neither replace those definitions nor add preservation obligations. Counterexamples illustrate violations within those premises. Verification routes describe what to examine, not completed implementation evidence (`rule:practice:invariant-adoption`), (`rule:practice:invariant-tests`).

**Fact (Code references are narrower than adoption)** · `fact:oinv:code` The package sources name only the invariant labels indexed at (`recall:oinv:grounds`), (`recall:oinv:amounts`) and (`recall:oinv:records`): answer-ground retention, exact amounts and canonical records. Their local assertions and tests check the particular constructed subjects described below, not all premises of those invariants. The supplied fold and four comparisons also have ordinary result tests without directly naming their invariant labels. The other entries retain design or guide verification obligations; a resolving citation or an adopted property is not evidence that its full check exists or has run (`rule:practice:assertion-labels`), (`verif:overify:invariants`), (`verif:rvalues:fold`), (`verif:rcompare:predicates`).

**Remark (Uniqueness is a theorem)** · `rem:oinv:theorem` The unique projection in (`thm:oraclelaw:unique`) stays a theorem under its stated premises, not an additional invariant or a claim that the evidence needed to establish an answer is available.

## Shared-chain operation · `sec:oinv:shared-chain`

**Recall (The shared-chain property)** · `recall:oinv:shared-chain` The defining property is (`inv:ovision:shared-chain`) in (`guide:oshared:concept`), with adoption in (`dec:ovision:shared-chain-adoption`); its scope includes query and optional mutation.

**Explanation (Grounds of nonexclusive operation)** · `expl:oinv:shared-chain` The configured native rules, supported interpretation and limits of available history are the premises in (`cond:ovision:candidate`). Intention does not establish inclusion, and a signature does not establish branch permanence, for the reasons in (`arg:ovision:transaction-proposed`) and (`arg:ovision:signed-block-orphan`). These grounds allow local coordination without assuming away independent actors; they promise neither complete discovery nor finality. The invariant defends (`prin:oprin:shared-chain`), (`prin:oprin:recognition-and-production`), (`prin:oprin:history-and-reliance`), (`prin:oprin:evidence-and-claims`) in the respects explained by (`arg:ovision:shared-chain-purpose`); that defence leaves these premises and limits unchanged.

**Counterexample (A signature treated as finality)** · `cex:oinv:shared-chain` A locally signed block is later orphaned by a valid selected branch that excludes its marker movement. Continuing to answer on the new branch from that movement solely because the signature was local, without renewed evidence or an unavailable result, violates the shared-chain property (`recall:oinv:shared-chain`), (`cond:ovision:candidate`). Keeping the old answer under its old branch basis is not that violation.

**Recall (Following and competing-effect checks)** · `recall:oinv:shared-chain-checks` The existing cases follow another actor's block, preserve orphaned observations and distinguish missing coverage in (`verif:chainnode:following`), then connect query, competing mutations and resource reconciliation in (`verif:overify:integrated-query`), (`verif:overify:integrated-mutation`) and (`verif:overify:integrated-resources`). Production adds the stale and orphaned candidate cases in (`verif:chainproduce:cases`). These remain integration obligations under (`gate:overify:integrated`); the package sources supply no complete shared-chain integration check yet.

## Tracking without authority · `sec:oinv:description-authority`

**Recall (The description-not-authority property)** · `recall:oinv:description-authority` The defining property is (`inv:oresource:description-not-authority`) in (`proposal:oresource:concept`), with adoption in (`dec:oresource:description-not-authority-adoption`); it covers held output descriptions and block-challenge descriptions.

**Explanation (Grounds of separate readiness)** · `expl:oinv:description-authority` Description membership selects a tracked subject; native condition, admitted capability and evidence establish readiness separately under (`setup:oresource:description-basis`). The public-witness, cooperative-condition, nonexclusive-key and attribution limits remain (`cav:oresource:description-authority`), and a watch is not a prerequisite for direct authority assessment (`expl:ochallenge:capability`). The invariant defends (`prin:oprin:watching-and-authority`) for the reason in (`arg:oresource:description-not-authority`); it does not promise usable signing, complete evidence or a universal condition interpreter.

**Recall (The watch-only counterexample)** · `recall:oinv:description-authority-violation` The existing case (`cex:oresource:description-authority`) promotes an externally controlled actor unit to spendable stock, or a watched federation condition to locally signable authority, from description membership alone. Tracking either subject without that promotion remains permitted.

**Recall (Tracking and readiness checks)** · `recall:oinv:description-authority-checks` The existing resource checks in (`verif:chainmatch:cases`) and (`verif:overify:integrated-resources`) include externally controlled tracked outputs that supply no spending capability, unknown viewing and separate usable stock. The Block cases in (`verif:chainproduce:cases`) include public correspondence without usable custody, evidence for the wrong parent and unsupported multi-signer conditions remaining unresolved. These are design verification obligations, not an implemented cross-domain check of this new invariant. Concrete matching, viewing, retention and signing evidence remain held by (`open:chaindesign:matching`), (`open:chaindesign:viewing`), (`open:chaindesign:observation-retention`) and (`open:chaindesign:signing`); this adoption adds no assertion or executable test.

## Evidence at establishment and reliance · `sec:oinv:evidence`

**Recall (The evidence property)** · `recall:oinv:evidence` The defining property is (`inv:oraclegraph:evidence`), adopted in (`dec:oraclegraph:evidence-adoption`), at both establishment and each reliance.

**Explanation (Grounds of situated evidence)** · `expl:oinv:evidence` The place of use is fixed by (`rule:oraclegraph:reliance`), and the continuation evidence by (`cond:oraclesummary:evidence`). Stored evidence depends on the admitted custody basis in (`assum:oraclestore:custody`); the assumed or established status of each premise remains explicit under (`req:oraclepremise:reliance`). None of these turns the mathematical projection into a claim of available evidence. The invariant defends (`prin:oprin:evidence-and-claims`), (`prin:oprin:shared-chain`), (`prin:oprin:history-and-reliance`) in the respects explained by (`arg:oraclegraph:evidence-purpose`); that defence leaves these premises and limits unchanged.

**Recall (The sibling counterexample)** · `recall:oinv:evidence-violation` The existing case (`cex:oraclegraph:sibling`) shows why a proof under one branch cannot justify inclusion under a sibling that omits its subject, even when public mappings agree; using it there would violate the evidence property.

**Recall (Wrong-subject evidence checks)** · `recall:oinv:evidence-checks` Wrong-subject evidence is assigned by (`verif:overify:invariants`); sibling evidence, unavailable predecessors and replies to an earlier question are concrete driver cases in (`verif:overify:driver`). Complete native, custody and driver integration remains held by (`gate:odesign:seams`) and (`open:odesign:store`); no full implementation check of this property is supplied by the existing local answer-ground assertions.

## Missing evidence and warranted absence · `sec:oinv:missing`

**Recall (The missing-evidence property)** · `recall:oinv:missing` The defining property is (`inv:composition:missing`), adopted in (`dec:composition:missing-adoption`), across query and chain operations.

**Explanation (Grounds of distinct outcomes)** · `expl:oinv:missing` Query outcomes and complete absence coverage are distinguished by (`judg:oracleanswers:outcomes`) and (`cond:oraclestore:absence`). Supply summaries and uncertain effects have the corresponding obligations in (`req:chainops:summary-answers`) and (`req:chainassets:honest-uncertainty`). Fresh aggregate accounting after cache loss keeps its separate meaning in (`dec:chainassets:fresh-start`); it supplies no assertion that earlier effects were absent. The invariant defends (`prin:oprin:evidence-and-claims`), (`prin:oprin:history-and-reliance`) in the respects explained by (`arg:composition:missing-purpose`); that defence leaves these premises and limits unchanged.

**Recall (The missing-frontier counterexample)** · `recall:oinv:missing-violation` The existing case (`cex:oraclesummary:missing`) drops a needed frontier while its token has pending keys. Reporting empty keys because all remaining records decode would manufacture absence from missing evidence.

**Recall (Unavailable is checked separately from empty)** · `recall:oinv:missing-checks` The existing supplied-value cases in (`verif:rvalues:preparation`) distinguish unavailable coordinates, explicit absence and complete empty operands; packages/oracle-reading/src/preparation.rs contains the corresponding local preparation tests. Driver and exchange coverage remains the separate obligation in (`verif:overify:driver`) and (`verif:chainnode:exchange`), with checkpoint cases in (`verif:chaincache:cases`). Local preparation tests are not a complete cross-domain evidence or durable-store check; those integrations remain held under (`open:odesign:store`) and (`open:chaindesign:exchange`).

## Answers and their basis · `sec:oinv:grounds`

**Recall (The answer-ground property)** · `recall:oinv:grounds` The defining property is (`inv:oracleanswers:grounds`), adopted in (`dec:oracleanswers:grounds-adoption`), including retained comparisons and guarded stored answers.

**Explanation (Grounds remain attached to their use)** · `expl:oinv:grounds` The keyed basis in (`pre:oracleanswers:basis`), the premise account in (`req:oraclepremise:reliance`) and the reliance place in (`rule:oraclegraph:reliance`) prevent a cache entry from becoming its own warrant. Lookup and delivery retain (`judg:oracleanswers:lookup`) and (`alg:oracleanswers:delivery`); concrete guard admission still belongs to (`open:composition:guard`). The invariant defends (`prin:oprin:evidence-and-claims`), (`prin:oprin:history-and-reliance`) in the respects explained by (`arg:oracleanswers:grounds-purpose`); that defence leaves these premises and limits unchanged.

**Counterexample (A result with another request's basis)** · `cex:oinv:grounds` Two requests have different retained bases but happen to yield equal values. Constructing the answer to the second request with the first request's basis loses the actual ground of that answer and violates (`recall:oinv:grounds`); equal result bytes do not repair the association (`pre:oracleanswers:basis`).

**Recall (Local ground checks and their limit)** · `recall:oinv:grounds-checks` Existing controlled wrong-basis checks are specified in (`verif:fnormcheck:grounds`) and (`verif:lwcheck:grounds`). packages/elements-oracle/src/state/final_records.rs names the invariant at its same-basis assertion; final_records/tests.rs includes final_record_grounds with a deliberately substituted basis and debug-assertion failure. Other construction and query answer boundaries name the same invariant. These checks retain local request identity; they do not prove authenticity or consumer guard admission. Whole lookup and delivery coverage remains (`verif:overify:driver`), (`open:composition:guard`).

## Retained established history · `sec:oinv:history`

**Recall (The retained-history property)** · `recall:oinv:history` The defining property is (`inv:oraclestore:retained-history`), adopted in (`dec:oraclestore:retained-history-adoption`), for established versions and publication identities.

**Explanation (Grounds of append-only meaning)** · `expl:oinv:history` Inheritance or replacement at a new movement preserves earlier and sibling versions by (`pf:oraclestore:history`) and (`proposal:oraclestore:versions`), with program deletion excluded by (`dec:oraclestore:no-deletion`). Physical loss, discarded memos, unestablished staging and stopped-scope reliance retain their separate limits (`cav:oraclestore:loss`), (`conv:oraclestore:work-records`), (`cav:oraclestore:stop-basis`). The invariant defends (`prin:oprin:history-and-reliance`) in the respects explained by (`arg:oraclestore:history-purpose`); that defence leaves these premises and limits unchanged.

**Counterexample (Replacing a sibling's established value)** · `cex:oinv:history` After establishing a token value on one branch, an implementation overwrites that row with a sibling branch's different value under the same retained identity. The earlier established value is no longer available as its own version; that violates (`recall:oinv:history`), even if the currently selected branch answers correctly (`proposal:oraclestore:versions`).

**Recall (Retention conformance remains an integration check)** · `recall:oinv:history-checks` Sibling overwrite is an existing check in (`verif:overify:invariants`); ancestor and sibling answers, completion, disposal exclusions and exact restored bytes are covered by (`verif:overify:store`). No complete durable retention check is implemented in the supplied packages; consumer adapter, custody and library evidence remain required under (`open:odesign:store`). A local framing test does not discharge retention.

## Canonical logical records · `sec:oinv:records`

**Recall (The deterministic-record property)** · `recall:oinv:records` The defining property is (`inv:oraclestore:same-records`), adopted in (`dec:oraclestore:same-records-adoption`), for equal scope and movement ancestry.

**Explanation (Grounds of canonical meaning)** · `expl:oinv:records` The delta and ordinal recipes in (`def:oraclestore:delta`) and (`def:oraclestore:ordinal`) support (`prop:oraclestore:determinism`), proved in (`pf:oraclestore:determinism`). Canonicalizing final meaning rather than insertion history is the reason; different scopes, sibling ancestry, evidence transcripts and physical layouts are not equated, and recipe changes retain (`rule:composition:versions`). The invariant defends (`prin:oprin:exact-subjects`), (`prin:oprin:evidence-and-claims`) in the respects explained by (`arg:oraclestore:records-purpose`); that defence leaves these premises and limits unchanged.

**Recall (The physical-insertion counterexample)** · `recall:oinv:records-violation` The existing case (`cex:oraclestore:physical`) omits a sibling's logical KeySet association because the physical object was inserted earlier elsewhere. Letting that omission change the digest makes discovery order alter the answer.

**Recall (Canonical-order checks already have local code)** · `recall:oinv:records-checks` Audit compares canonical changes, public bytes and digest under (`verif:oraclestore:audit`). The existing permutation, rank and framing cases are (`verif:fnormcheck:order`), (`verif:fnormcheck:grounds`) and (`verif:fframe:controls`). packages/elements-oracle/src/state/final_records.rs and src/records.rs name the invariant in stream-order and measured/written checks; final_records/tests.rs contains final_record_order and final_record_grounds. Those tests cover supplied normalization and framing, not the complete chain-to-established-record pipeline or custody (`verif:overify:store`).

## Complete movements · `sec:oinv:completion`

**Recall (The completion property)** · `recall:oinv:completion` The defining property is (`inv:oraclestore:complete-movements`), adopted in (`dec:oraclestore:complete-movements-adoption`), for exposing projected answers only through exact completion.

**Explanation (Grounds of one visible extent)** · `expl:oinv:completion` Exact validation, one completion and its visibility boundary are (`req:oraclestore:exact`), (`proposal:oraclestore:completion`) and (`postc:oraclestore:visible`). Hiding partial writes relies on the consumer admission in (`open:composition:adapter`); uncertain completion follows (`proto:oraclestore:uncertain`). Neither a header alone nor a marker-error receipt becomes successful state (`cav:oraclestore:partial`), (`def:oracleanswers:error-receipt`). The invariant defends (`prin:oprin:evidence-and-claims`), (`prin:oprin:exact-subjects`) in the respects explained by (`arg:oraclestore:completion-purpose`); that defence leaves these premises and limits unchanged.

**Recall (The equal-count counterexample)** · `recall:oinv:completion-violation` The existing case (`cex:oraclestore:extent`) gives equal counts with different token associations and a late ordinal outside the completed extent. Counting alone cannot justify exposing either as the validated completed subject.

**Recall (Completion and uncertainty conformance)** · `recall:oinv:completion-checks` The existing checks are partial exposure in (`verif:overify:invariants`), exact extents and uncertain completion in (`verif:overify:store`), and no partially published result after failures in (`verif:overify:resources`). No complete staging/completion adapter check is implemented in the supplied packages; concrete store conformance and admission remain under (`open:odesign:store`).

## Exact amounts · `sec:oinv:amounts`

**Recall (The exact-amount property)** · `recall:oinv:amounts` The defining property is (`inv:composition:exact-amounts`), adopted in (`dec:composition:exact-amounts-adoption`), across oracle totals, frame comparison and chain preparation.

**Explanation (Grounds of asset-separated integers)** · `expl:oinv:amounts` Gross totals and per-asset planning retain (`def:oraclelaw:gross`), (`def:chainassets:plan`) and (`rule:chainops:aggregate-count`). Exact integer operations preserve that meaning; native quantity bounds in (`calc:chainassets:amounts`) do not become cumulative-gross bounds. Unrepresentable semantic values and failed required allocations keep the distinct outcomes in (`req:composition:limits`); neither admits approximate success. The invariant defends (`prin:oprin:evidence-and-claims`), (`prin:oprin:exact-subjects`) in the respects explained by (`arg:composition:amounts-purpose`); that defence leaves these premises and limits unchanged.

**Counterexample (A different asset pays the balance)** · `cex:oinv:amounts` A preparation owes nine units of asset A but has nine units only of distinct asset B. Reporting the A column balanced by adding B's amount violates (`recall:oinv:amounts`), even though the untyped numerical totals agree (`def:chainassets:plan`).

**Recall (Exact arithmetic and asset-subject checks)** · `recall:oinv:amounts-checks` Existing wide carry and equality cases are (`verif:rvalues:roles`), exact totals and frames meet in (`verif:fframe:integration`), and construction checks asset-column membership under (`verif:bcheck:grounds`). packages/elements-construction/src/amounts.rs names the invariant in assert_amount_belongs_to; packages/elements-oracle/src/predicates.rs names it in the burn-subject check. Ordinary arithmetic tests also exist in oracle-reading/src/amount.rs and elements-oracle/src/state.rs. These local checks do not establish native issuance acceptance or full operated supply evidence (`verif:chainsupply:opening`).

## Supplied-value fold state · `sec:oinv:fold`

**Recall (The supplied-fold property)** · `recall:oinv:fold` The defining property is (`inv:oracleanswers:fold-state`), adopted in (`dec:oracleanswers:fold-state-adoption`), within validated supplied-value transitions.

**Explanation (Grounds of a complete prefix state)** · `expl:oinv:fold` The independent state and complete transition are (`def:oracleanswers:state`) and (`def:oracleanswers:fold`), with the prefix argument in (`arg:oracledocs:prefix-state`) and atomic exposure in (`req:oracleanswers:atomic-fold`). Target totals and complete token lists retain distinct domains; document association remains a separate requirement at (`sig:opublish:association`). The invariant defends (`prin:oprin:evidence-and-claims`), (`prin:oprin:exact-subjects`) in the respects explained by (`arg:oracleanswers:fold-purpose`); that defence leaves these premises and limits unchanged.

**Recall (The equal-union counterexample)** · `recall:oinv:fold-violation` The existing case (`cex:oracleanswers:grouping`) has different KeySet-name lists with equal word unions. Retaining only the union would lose a required whole-list replacement, even though membership queries happen to agree.

**Recall (Fold checks exist without a labelled assertion)** · `recall:oinv:fold-checks` The existing transition and refusal cases are (`verif:oreading:domains`), (`verif:rvalues:fold`) and (`verif:rvalues:resources`). packages/oracle-reading/src/fold.rs contains fold_orders_are_domain_specific, fold_is_atomic_and_empty_change_advances_word and fold_reservation_panic_keeps_state. They exercise retained zeros, separate domains, complete replacements and unchanged prior state after failure; the source does not directly cite this invariant label. Supplied-value tests do not establish document association or chain truth (`open:opublish:replacement`).

## Order at the supplied position · `sec:oinv:order`

**Recall (The Order property)** · `recall:oinv:order` The defining comparison is (`inv:oracleread:order`); its adoption is part of (`dec:oracleread:four-comparisons-adoption`).

**Explanation (Grounds of the selected commitment)** · `expl:oinv:order` The reading compares supplied values rather than recalculating the consumer's epoch (`mot:oracleread:question`). Carried and proposed positions are distinct in (`def:oracleread:position`) and (`expl:oracleread:movements`); complete operands and an available position remain required (`recall:oracleread:operands`). Root calculation and consumer closure stay outside the comparison (`cav:oracleread:scope`). The invariant defends (`prin:oracleread:four-comparisons`), (`prin:oprin:evidence-and-claims`), (`prin:oprin:exact-subjects`) in the respects explained by (`arg:oracleread:order-purpose`); that defence leaves these premises and limits unchanged.

**Recall (The wrong-position counterexample)** · `recall:oinv:order-violation` The existing case (`cex:oracleanswers:position`) substitutes entry i's word for the following carried word. Equal-looking wrapper validity cannot justify comparing that other commitment.

**Recall (Order result checks)** · `recall:oinv:order-checks` The root-change and zero-root controls are already in (`verif:rcompare:predicates`), with verdict construction checked by (`verif:rcompare:assertion`). packages/oracle-reading/src/comparison.rs implements order and exercises it in four_predicates_change_independently. These are ordinary result checks, not an invariant-labelled assertion or verification of how the root was calculated.

## Frame amounts · `sec:oinv:frame`

**Recall (The Frame property)** · `recall:oinv:frame` The defining comparison is (`inv:oracleread:frame`); its adoption is part of (`dec:oracleread:four-comparisons-adoption`).

**Explanation (Grounds of the exact supplied rows)** · `expl:oinv:frame` Gross meaning is fixed by (`def:oraclelaw:gross`); row association and completeness remain supplied obligations under (`recall:oracleread:operands`). The conditional amount-range argument (`arg:oracleread:amount-range`) is neither a closure premise nor permission to round or cap cumulative arithmetic. The invariant defends (`prin:oracleread:four-comparisons`), (`prin:oprin:evidence-and-claims`) in the respects explained by (`arg:oracleread:frame-purpose`); that defence leaves these premises and limits unchanged.

**Recall (Unequal rows and the limit of equal totals)** · `recall:oinv:frame-violation` The failing row in (`ex:oracleread:frame`) compares a written eight with a selected total of nine; reporting Holds for it would violate Frame. The existing counterexample (`cex:oracleread:aggregate`) separately excludes an inference from equal totals to equal burn identities; it is a limit of what a successful comparison establishes, not a reason to reject equal amounts.

**Recall (Frame result checks)** · `recall:oinv:frame-checks` Written-nine-to-eight, present zero, warranted absence and unavailable target controls are already in (`verif:rcompare:predicates`) and (`verif:rvalues:preparation`). packages/oracle-reading/src/comparison.rs implements frame and tests its result in four_predicates_change_independently. Those ordinary tests do not authenticate row completeness, Actor association or chain evidence (`cav:oracleread:scope`).

## Authority for the recorded author · `sec:oinv:authority`

**Recall (The Authority property)** · `recall:oinv:authority` The defining comparison is (`inv:oracleread:authority`); its adoption is part of (`dec:oracleread:four-comparisons-adoption`).

**Explanation (Grounds of membership in the selected key set)** · `expl:oinv:authority` The recorded author opening and selected window give the subjects in (`def:oracleread:opening`) and (`def:oraclelaw:keys`), using the operands of (`recall:oracleread:operands`). The interpretation limit is (`cav:oracleread:supplied-set`): a match among supplied opaque words is not a signature check or proof of complete key-document extraction. The invariant defends (`prin:oracleread:four-comparisons`), (`prin:oprin:evidence-and-claims`) in the respects explained by (`arg:oracleread:authority-purpose`); that defence leaves these premises and limits unchanged.

**Recall (The substituted-author counterexample)** · `recall:oinv:authority-violation` The existing case (`cex:oracleread:author-binding`) supplies only another recognized token's word. Accepting it for the act's recorded author would test a different subject; the successful and failing word-set cases remain (`ex:oracleread:key`).

**Recall (Authority result and membership checks)** · `recall:oinv:authority-checks` The existing controls are (`verif:rcompare:predicates`) and (`verif:rcompare:membership`): change the supplied word set, retain author association, and exercise empty and repeated word sets and vacuous success without new acts; a missing word set is told apart from an empty one in (`verif:rvalues:preparation`). packages/oracle-reading/src/comparison.rs and src/membership.rs contain ordinary result and subject-isolation tests; those do not prove consumer extraction or cryptographic authority.

## Naming without aliasing · `sec:oinv:naming`

**Recall (The Naming property)** · `recall:oinv:naming` The defining comparison is (`inv:oracleread:naming`); its adoption is part of (`dec:oracleread:four-comparisons-adoption`).

**Explanation (Grounds of the supplied name relation)** · `expl:oinv:naming` The domain of recorded and new authors is supplied under (`recall:oracleread:operands`); openings have the meaning in (`def:oracleread:opening`). Injectivity is checked on those required names, not as proof of catalogue truth or continuity with another epoch (`cav:oracleread:scope`). The invariant defends (`prin:oracleread:four-comparisons`), (`prin:oprin:evidence-and-claims`), (`prin:oprin:exact-subjects`) in the respects explained by (`arg:oracleread:naming-purpose`); that defence leaves these premises and limits unchanged.

**Counterexample (Two required authors alias one token)** · `cex:oinv:naming` With complete operands at an available position, distinct required author names x and y both open to the same recognized token. Reporting Naming as Holds merely because each opening is individually recognized violates (`recall:oinv:naming`); repeated acts by one author are not this case (`recall:oracleread:operands`).

**Recall (Naming result checks)** · `recall:oinv:naming-checks` The existing alias control is in (`verif:rcompare:predicates`), which also distinguishes repeated acts by one author and unused supplied openings. packages/oracle-reading/src/comparison.rs implements naming and tests its result in four_predicates_change_independently. No invariant-labelled assertion or proof of catalogue provenance follows from that ordinary comparison test.

## Controlled-stock reconstruction · `sec:oinv:stock`

**Recall (The reconstruction property)** · `recall:oinv:stock` The defining property is (`inv:chainops:reconstructed-stock`), adopted in (`dec:chainops:reconstructed-stock-adoption`), for its named-block evidence and admitted descriptor basis.

**Explanation (Grounds of reconstruction apart from the cache)** · `expl:oinv:stock` Reconstruction follows (`alg:chainops:rebuild`) and the presently usable purpose match in (`def:chaincap:match`), on the explicit profile of (`alg:chainops:begin`). Complete scan and opening evidence remain premises; partial evidence proves no absence (`cav:chainops:scan`), (`req:chainassets:public-openings`). Live reservations and remembered issuance totals retain the separate meanings in (`def:chainops:liquidity`) and (`def:chainops:asset-summary`). The invariant defends (`prin:devchain:no-cache-authority`), (`prin:oprin:evidence-and-claims`) in the respects explained by (`arg:chainops:reconstruction-purpose`); that defence leaves these premises and limits unchanged.

**Counterexample (A cache erases reconstructed stock)** · `cex:oinv:stock` Two reconstructions have the same complete evidence, admitted descriptors and named block, including one controlled unspent fee-asset output. One omits the output solely because its faucet supply cache is empty while the other reports it. That cache-dependent stock difference violates (`recall:oinv:stock`); a different reservation or unavailable opening is a different question (`alg:chainops:rebuild`).

**Recall (Reconstruction witnesses remain owed)** · `recall:oinv:stock-checks` The empty, stale and populated cache comparison is already in (`verif:chainmatch:cases`), with actual opening and successor-issuance witnesses in (`verif:chainsupply:opening`) and aggregate checkpoint controls in (`verif:chaincache:cases`). The supplied packages contain no implemented complete native stock-reconstruction check; native, matching and viewing admissions remain (`gate:chaindesign:native-types`), (`open:chaindesign:matching`) and (`open:chaindesign:viewing`).

## The fixed internal point · `sec:oinv:fixed-point`

**Recall (The fixed-point property)** · `recall:oinv:fixed-point` The defining property is (`inv:lineagecontract:fixed-internal-point`), adopted in (`dec:lineagecontract:fixed-internal-point-adoption`), for the internal point used by the lineage program.

**Explanation (Grounds of the fixed definition)** · `expl:oinv:fixed-point` The derivation is defined by (`def:lineagecontract:internal`) and argued in (`arg:lineagecontract:fixed-internal-point`), with source correspondence and its limits in (`obs:lineagecontract:correspondence`). Neither the lift nor adoption establishes absence of a usable key-path secret, an enforcement warrant or native transaction validity (`cav:lineagecontract:warrant`). The invariant defends (`prin:oprin:exact-subjects`) in the respects explained by (`arg:lineagecontract:preservation-purpose`); that defence leaves these premises and limits unchanged.

**Counterexample (The other lift of the same coordinate)** · `cex:oinv:fixed-point` An implementation retains the specified x coordinate but chooses its odd-y lift as the internal point. Equal x bytes alone then conceal a different point and violate (`recall:oinv:fixed-point`); this is not the possibly different parity of the later tweaked output key (`def:lineagecontract:internal`), (`verif:lccalc:assertions`).

**Recall (Fixed-definition checks remain specified)** · `recall:oinv:fixed-point-checks` The existing guide specifies the first-use debug correspondence assertion and independent constants in (`verif:lccalc:assertions`), with corrupted-definition and arithmetic seam cases in (`verif:lcfixtures:arithmetic`). No fixed-internal-point assertion or implemented derivation check exists in the supplied packages; the current lineage component checks supplied consistency and retained grounds. Primitive and native realization evidence remain held under (`gate:lcontract:dependencies`) and (`verif:lineagereal:controls`).
