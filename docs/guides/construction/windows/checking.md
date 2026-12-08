# Check starting, target and pending in order · `guide:wccheck:core`

**Rule (One ordered outcome path)** · `rule:wccheck:order` The public call runs starting, target and pending under (`sig:dwindow:check`). The table below refines those algorithms into a first applicable semantic answer; a later phase cannot replace it. A required allocation failure at the work actually reached panics immediately, without searching for another semantic answer. No upfront normalization of later operands changes this order (`alg:dwindow:starting`), (`alg:dwindow:target`), (`alg:dwindow:pending`), (`req:oborder:allocation`).

**Table (Precedence of answers)** · `tab:wccheck:precedence`

|Order|Check|First outcome|
|-----|-----|-------------|
|1|Request presence: mode, context, actor/creation association, version, pairing, basis|Need MissingOperand in RequestRole order|
|2|Creation with either change expression|Refused InvalidMode|
|3|Version not exactly [0,0,0], or pairing Other|Refused BadVersionOrPairing|
|4|WindowBasisView::Missing|Need StartingBasis with its role|
|5|Basis variant not corresponding to request mode|Refused ConflictingSubject(StartingBasis)|
|6|Matching variant metadata presence: context, subject, actor or creation association|Need StartingBasis in that field order|
|7|Metadata equality: context, subject variant and fields, actor/creation association|Refused ConflictingSubject(Request) for a contradiction within the request, otherwise ConflictingSubject(StartingBasis)|
|8|Recognition, coverage and required counted/set dependencies in the order below|Need StartingBasis with first missing role|
|9|Counted-window/initial-anchor consistency|Refused ConflictingSubject(CountedWindow)|
|10|Repeated set-name agreement after word normalization|Refused ConflictingSetAssociation with first conflicting source-position pair|
|11|Computed effective set versus supplied S|Refused StartingSetMismatch|
|12|Add and drop overlap for a change expression|Refused AddDropConflict with least raw word|
|13|CompleteAndChanges explicit T versus computed target|Refused TargetMismatch|
|14|Pending projection, coverage and field presence in the order below|Need PendingBasis with first missing role|
|15|Pending metadata, links and distinct subjects|Refused ConflictingPendingSubject with first implicated location|
|16|First Unresolved effect in supplied effect order|Need UnresolvedEffect with its correlation|
|17|WindowSelection::LaterWindow|Need LaterWindowRealization|
|18|Open word not in T|Refused IncompatibleOpenWords with least raw word|
|19|All checks and private result allocation complete|PlanConsistent|

**Algorithm (Starting metadata before dependencies)** · `alg:wccheck:starting` Require all six request roles before testing the expression or version; the actor/creation role is the inner Option of the present mode. Only Creation with Changes or CompleteAndChanges gives InvalidMode. Require the basis projection before any equality: a Missing variant gives StartingBasis, never a comparison with an invented context. For a corresponding Existing or Creation variant, require all its metadata Options in table order before equality. Compare the context using same_context, then the BasisSubject variant and its fields, then the actor or creation association. Existing subjects compare scope by same_basis, movement and path by same_subject, and anchor tags and subjects; Creation subjects compare creation by same_issuance, then path and anchor by same_subject. In the subject step the request's own subject variant is checked against its mode first, conflicting at Request, before the projection's subject is compared, conflicting at StartingBasis; a mode association unequal to the request's own Creation subject also conflicts at Request, and every other metadata disagreement at StartingBasis. Actor assets compare their complete raw bytes; creation associations use same_issuance, requiring the mode's association, both Creation subjects and the CreationWindowBasis association all to agree. Thus absent metadata wins over contradiction in another metadata field; after metadata is present, its contradiction wins over a missing later dependency (`alg:dwindow:starting`), (`schema:wcvalues:basis`).

**Algorithm (Require the complete effective basis)** · `alg:wccheck:dependencies` After matching metadata, Existing requires recognized=true, complete=true, then counted present, in that order. Counted requires its subject, its sets slice, then each row's association followed by words in source-index order; check presence for all rows before duplicate-name comparisons. Creation requires complete=true and has no counted dependencies or S. Missing fields or false recognition/coverage give their StartingRole. With all dependencies present, KnownNoCountedWindow requires an Initial anchor and yields an empty effective set; Counted requires a Counted anchor equal to its supplied subject. A contradictory anchor gives ConflictingSubject(CountedWindow). Creation requires a Creation subject as checked earlier. Never normalize missing dependencies into an empty union (`schema:dwindow:basis`), (`alg:dwindow:starting`).

**Algorithm (Names agree before their union answers)** · `alg:wccheck:sets` For Counted, normalize each complete row's words once into private sorted distinct storage. Gather an index of name, source position and normalized-row reference; reserve the complete row count and sort by raw 32-byte name then source position. Within a group, compare every repeated association with the first using same_subject and every normalized word set with the first. Record a conflicting pair as first occurrence and earliest unequal repeat; among groups choose the pair with least second source position, then least first position. Only after no group conflicts, gather all row words into one reserved batch, sort and deduplicate, obtaining the effective union. This avoids merging each row into a growing prefix. Normalize the caller's S and compare the complete sets, yielding StartingSetMismatch if unequal. Creation skips this comparison. Normalization has set semantics, not document validation; name equality cannot excuse conflicting associations (`alg:dwindow:starting`), (`dec:dwindow:entries`), (`alg:wcstorage:buffers`).

**Algorithm (Complete target algebra)** · `alg:wccheck:target` For Complete normalize its full target. For a change expression normalize A and D, then scan both sorted lists for overlap and report the least common raw word before computing anything that could be a successful target. Compute S minus D by a two-cursor linear difference and union that result with A by a linear ordered merge that coalesces equal words. For CompleteAndChanges normalize its explicit T and require equality with that result. Adding an existing word and dropping an absent one remain no-ops; equal repeats inside a collection are collapsed. Keep every retained identity and permit empty T. These steps allocate only private vectors through (`req:wcstorage:helper`); no earlier declaration is removed (`alg:dwindow:target`), (`cor:oraclelaw:key-window`).

**Algorithm (Require pending fields before their consistency)** · `alg:wccheck:pending-fields` PendingWindowView::Missing gives its PendingBasis reason. Supplied requires complete=true, then context, actor, basis, closed slice, open entry and effects slice; next require each closed entry's subject, preceding and words in source order, then the open entry's subject, preceding and words. Missing any gives the corresponding PendingRole before any pending equality or effect classification. Empty closed/effect/word slices are present. This ordering makes missing coverage or a missing later pending field win over a contradictory supplied pending subject, as (`alg:dwindow:pending`) requires its projection before comparisons. It does not inspect pending fields before starting and target finish (`schema:wcvalues:pending`), (`tab:wccheck:precedence`).

**Algorithm (Check links, then unresolved effects, then open words)** · `alg:wccheck:pending` Compare pending context, ActorSubject and BasisSubject with the request and its matched starting basis in that order, using the same complete equality methods; a disagreement gives ConflictingPendingSubject(PendingBasis). Start with the subject in the matching Counted or Initial anchor; for Creation use its initial anchor. Walk closed entries in supplied order, then open: first require the preceding subject to match the retained previous subject, then require this subject to differ from the anchor and all earlier entry subjects, then advance previous. A broken link or repeat gives ConflictingPendingSubject at Closed(index) or Open. Finally require the open subject to match SelectedOpen when selected; a mismatch gives that same Open refusal. No byte or pointer order establishes chronology. After all consistency checks, report the first Unresolved effect, then LaterWindowRealization if requested. Otherwise normalize open P, require P to be a subset of T and report the least unwanted word. Compute remaining T minus P by linear difference. Normalize closed word sets separately and retain them in supplied path order with their original subjects; do not merge them into P or S. Construct the complete plan only after those owned results exist (`alg:dwindow:pending`), (`def:wcvalues:plan`), (`cav:dwindow:activation`).

**Argument (Equality is sufficient for opaque links)** · `arg:wccheck:subjects` The native roles offer equality, not a sortable encoding. Check a window subject against the borrowed earlier subjects with an iterative scan; at n windows this costs O(n squared) opaque equality comparisons and no owned index. This is not repeated vector insertion or an invented ordering. Word and name indexes still use O(b log b) sorting and linear grouping/merge for b gathered entries, including the cost of each compared normalized word list. All traversals walk finite supplied slices without content-driven recursion. No map, resource quota or guessed hash is introduced merely to avoid an equality scan (`schema:dwindow:pending`), (`dec:dwindow:entries`), (`req:oborder:traversal`).

**Verification (Public-call boundary cases)** · `verif:wcverify:cases` Start from one valid Existing fixture with S={d,e}, A={f}, D={d}, compatible P={e} and two linked closed pending windows. Through check_next_window require target {e,f}, remaining {f}, retained closed content in supplied order and exact input borrows. Also run Complete, matching CompleteAndChanges, Creation with complete initial target, KnownNoCountedWindow with empty S, and empty T with empty P. The cases below modify that fixture through the same public call, with all earlier phases otherwise valid; each boundary case adds a later-phase fault to confirm that its earlier reason wins. No private-helper mirror supplies confidence (`verif:dwindow:cases`), (`crit:wcguide:confidence`).

**Table (Focused modifications and results)** · `tab:wcverify:cases`

|Modification|Expected public result|
|------------|----------------------|
|Each absent request role, with a later role also absent; an absent context with Creation plus a change expression|First MissingOperand in the six-role order|
|Creation plus a change expression and bad version|InvalidMode|
|Each nonzero version component, or Other pairing; missing basis too|BadVersionOrPairing|
|Missing basis versus a corresponding supplied basis with absent metadata|StartingBasis, never an empty set or default-context conflict|
|Basis variant not matching the request mode, with its metadata also absent|ConflictingSubject(StartingBasis)|
|Request subject variant contradicting its own mode, or a Creation mode association unequal to its own subject, with a projection mismatch too|ConflictingSubject(Request)|
|Absent metadata plus another contradictory metadata value|StartingBasis for missing metadata|
|Present contradictory context/actor/subject or creation association plus missing later dependency|ConflictingSubject before that later dependency need|
|False recognition, false completeness, missing counted field, subject, sets or a row association/words|StartingBasis in dependency order|
|A missing row association or words, with a contradictory anchor too|StartingBasis before ConflictingSubject(CountedWindow)|
|KnownNoCountedWindow with Counted anchor, or unequal counted subject with conflicting repeated set names too|ConflictingSubject(CountedWindow)|
|Equal repeated set names versus unequal association or word sets, the conflict also with an effective set unequal to S|Consistency versus ConflictingSetAssociation with source positions|
|Established set unequal to S, plus add/drop overlap|StartingSetMismatch|
|A and D overlap; explicit target also wrong|AddDropConflict for least raw overlapping word|
|Disjoint A/D and wrong explicit T; pending missing too|TargetMismatch|
|Pending missing coverage/field and a contradictory present subject|PendingBasis first|
|Wrong pending context/actor/basis; broken link; repeated anchor/closed/open subject; wrong selected open|ConflictingPendingSubject before an unresolved effect|
|Unresolved effect and LaterWindow selection|UnresolvedEffect|
|LaterWindow and incompatible open words|LaterWindowRealization|
|Compatible selected open with an extra unwanted word|IncompatibleOpenWords; no truncated target|
|Repeated words, no-op add/drop, shuffled word and named-set discovery|Same normalized computed sets and equivalent retained subjects; original operand order retained separately|
|Closed pending content different from both S and T|Distinct retained closed window; no rebase or activation claim|
|Reservation failure after private progress|Exact panic, no answer, unchanged borrowed operands and earlier plan (`verif:wcstorage:failure`)|

**Rule (Assertions retain their adopted ground)** · `rule:wcverify:assertions` These semantic cases use ordinary test assertions through the public result. The guide adds no debug assertion or new invariant: private constructors and immutable borrowing enforce the result boundary. If implementation introduces a debug assertion for an adopted property, cite that property's existing label and exercise the assertion under (`rule:practice:assertion-labels`) and (`rule:practice:invariant-tests`); no assertion may claim that supplied consistency is authenticated evidence (`cav:wcvalues:basis`).
