# Borrow the intention and its supplied grounds · `guide:wcvalues:core`

**Definition (Native roles and equality)** · `def:wcvalues:native` Use one type parameter N implementing WindowNativeTypes: ConstructionReportTypes, with the additional static method same_subject(left: &Self::EvidenceSubject, right: &Self::EvidenceSubject) -> bool for complete association equality. Reuse ConstructionReportTypes and its ConstructionNativeTypes supertrait from the existing public preparation and intent modules: RequestedContext, IssuanceIntent, Basis and EvidenceSubject keep those roles. Use its same_context, same_issuance and same_basis methods, not pointer identity or a new generic Eq bound. No ConstructionProducerPort is required. The extra method compares the existing EvidenceSubject role; it introduces no native layout, hash, ordering or acquisition capability. Opaque values remain borrowed; no Clone, Debug, serialization or static-lifetime requirement is added (`def:trequest:native-roles`), (`schema:dwindow:pending`), (`cav:wcvalues:basis`).

**Convention (Plain values and absence)** · `conv:wcvalues:plain` Reuse elements-witness-types::NativeAsset and elements-oracle::border::FamilyVersion. DeclarationWord uses the existing construction representation [u8;32]; do not add another word newtype. Supplied set names borrow [u8;32], the raw fixed-name role already present in the evaluator's public Window record; this is a name projection, not a document encoding or a new dependency on the reading crate. Normalize only the supplied word collections whose meaning is a set. Required optional fields represent missing operands; Some(&[]) is a present empty collection. InterpretationPairing has KeyDocumentV0 and Other as inspected tags for the selected pairing of (`conv:ddeclare:selection`); a tag supplies no interpretation evidence. FamilyVersion is checked as exactly [0,0,0] (`conv:rivalues:plain`), (`tab:ostate:records`), (`schema:dwindow:request`).

**Schema (Request shapes)** · `schema:wcvalues:request` Implement the types below in windows::values and re-export their public names. Every reference uses lifetime 'a and borrows immutable values; all struct fields in the request/projections are public. The expression and window selection are required Rust values, so no missing expression is manufactured. The six optional-role checks follow (`tab:wccheck:precedence`). ExistingActor's starting set may be empty but may not be omitted; Creation has no starting set field (`schema:dwindow:request`), (`alg:dwindow:starting`).

**Table (Concrete request fields)** · `tab:wcvalues:request`

|Type|Fields or variants|
|----|------------------|
|NextWindowIntent<'a,N>|mode: Option<WindowMode<'a,N>>; context: Option<&'a N::RequestedContext>; version: Option<FamilyVersion>; pairing: Option<InterpretationPairing>; basis: Option<&'a BasisSubject<'a,N>>; selection: WindowSelection<'a,N>; expression: TargetExpression<'a>|
|WindowMode<'a,N>|ExistingActor { actor: Option<NativeAsset>, starting: &'a [[u8;32]] }; Creation { association: Option<&'a N::IssuanceIntent> }|
|InterpretationPairing|KeyDocumentV0; Other|
|TargetExpression<'a>|Complete(&'a [[u8;32]]); Changes { add: &'a [[u8;32]], drop: &'a [[u8;32]] }; CompleteAndChanges { target: &'a [[u8;32]], add: &'a [[u8;32]], drop: &'a [[u8;32]] }|
|WindowSelection<'a,N>|SelectedOpen(&'a N::EvidenceSubject); LaterWindow(&'a N::EvidenceSubject)|
|WindowAnchor<'a,N>|Counted(&'a N::EvidenceSubject); Initial(&'a N::EvidenceSubject)|
|BasisSubject<'a,N>|Existing { scope: &'a N::Basis, movement: &'a N::EvidenceSubject, path: &'a N::EvidenceSubject, anchor: WindowAnchor<'a,N> }; Creation { association: &'a N::IssuanceIntent, path: &'a N::EvidenceSubject, anchor: &'a N::EvidenceSubject }|
|ActorSubject<'a,N>|Existing(NativeAsset); Creation(&'a N::IssuanceIntent)|

**Schema (Starting projection)** · `schema:wcvalues:basis` WindowBasisView has the concrete variants below. Structural presence, recognition and completeness remain supplied claims; the checker does not turn them into evidence. Missing(role) names what the adapter could not project. Within Existing, the presence/equality/dependency order is fixed by (`alg:wccheck:starting`), so a missing later set cannot overwrite an already detected subject contradiction. KnownNoCountedWindow is available only through a recognized complete Existing projection, never as the default for Missing (`schema:dwindow:basis`).

**Table (Concrete starting basis fields)** · `tab:wcvalues:basis`

|Type|Fields or variants|
|----|------------------|
|WindowBasisView<'a,N>|Missing(StartingRole); Existing(ExistingWindowBasis<'a,N>); Creation(CreationWindowBasis<'a,N>)|
|ExistingWindowBasis<'a,N>|context: Option<&'a N::RequestedContext>; subject: Option<&'a BasisSubject<'a,N>>; actor: Option<NativeAsset>; recognized: bool; complete: bool; counted: Option<CountedSets<'a,N>>|
|CreationWindowBasis<'a,N>|context: Option<&'a N::RequestedContext>; subject: Option<&'a BasisSubject<'a,N>>; association: Option<&'a N::IssuanceIntent>; complete: bool|
|CountedSets<'a,N>|KnownNoCountedWindow; Counted { subject: Option<&'a N::EvidenceSubject>, sets: Option<&'a [NamedWindowSet<'a,N>]> }|
|NamedWindowSet<'a,N>|name: &'a [u8;32]; association: Option<&'a N::EvidenceSubject>; words: Option<&'a [[u8;32]]>|
|StartingRole|Projection, Context, Subject, Actor, CreationAssociation, Recognition, Coverage, CountedWindow, CountedSubject, Sets, SetAssociation(usize), SetWords(usize)|

**Schema (Pending projection)** · `schema:wcvalues:pending` PendingWindowView is Missing(PendingRole) or Supplied(PendingWindows). Its fields are below. Entry fields may be absent and are checked before subject comparisons. Composition is obliged to supply the predecessor links from its acquired path, anchored at the selected counted window or initial path, and to include all relevant live correlations; this is a caller obligation, not a call provided here. No pointer address establishes a link. Closed entries retain their supplied sequence order, with open last; word sets inside each entry do not impose chronology (`schema:dwindow:pending`), (`gate:dwindow:realization`).

**Table (Concrete pending fields)** · `tab:wcvalues:pending`

|Type|Fields or variants|
|----|------------------|
|PendingWindows<'a,N>|context: Option<&'a N::RequestedContext>; actor: Option<ActorSubject<'a,N>>; basis: Option<&'a BasisSubject<'a,N>>; complete: bool; closed: Option<&'a [PendingWindowEntry<'a,N>]>; open: Option<&'a PendingWindowEntry<'a,N>>; effects: Option<&'a [WindowEffect<'a,N>]>|
|PendingWindowEntry<'a,N>|subject: Option<&'a N::EvidenceSubject>; preceding: Option<&'a N::EvidenceSubject>; words: Option<&'a [[u8;32]]>|
|WindowEffect<'a,N>|Settled(&'a N::EvidenceSubject); Unresolved(&'a N::EvidenceSubject)|
|PendingRole|Projection, Coverage, Context, Actor, Basis, Closed, Open, Effects, ClosedSubject(usize), ClosedPreceding(usize), ClosedWords(usize), OpenSubject, OpenPreceding, OpenWords|

**Signature (Borrowed call and private construction)** · `sig:wcvalues:call` Export windows::check_next_window<'a,N: WindowNativeTypes>(intent: &'a NextWindowIntent<'a,N>, basis: &'a WindowBasisView<'a,N>, pending: &'a PendingWindowView<'a,N>) -> NextWindowPlanAnswer<'a,N>. Retain all three exact references even on refusal or need. Store a private outcome enum containing the owned plan or its reason; expose outcome(&self) -> NextWindowOutcome<'_,'a,N> with PlanConsistent(&NextWindowPlan), Refused(&NextWindowRefused) and Need(&NextWindowNeed). Only checking constructs the answer or plan; fields and internal constructors are private to windows, with no public conversion from raw vectors or projections. Accessors lend the input references and result slices. The answer borrows its grounds for its full lifetime and cannot mutate them (`sig:dwindow:check`), (`judg:dwindow:answer`).

**Definition (Owned result, borrowed authority)** · `def:wcvalues:plan` NextWindowPlan privately retains the same input references, an optional normalized starting Vec<[u8;32]> for ExistingActor, the complete target Vec<[u8;32]>, remaining Vec<[u8;32]>, normalized open words, and a Vec<ClosedWindowPlan<'a,N>> in supplied closed-window order. Each ClosedWindowPlan retains borrowed subject and preceding subject plus its own normalized Vec<[u8;32]> words. No opaque value is cloned. Read-only accessors expose these results and original correlations; no accessor returns readiness, evidence or a native declaration. Equal computed plans from shuffled word input means equal normalized values and equivalent subjects, not identical pointers or identical original operand sequences (`alg:dwindow:pending`), (`cav:dwindow:activation`), (`alg:wcstorage:buffers`).

**Judgment (Concrete reason payloads)** · `judg:wcvalues:reasons` NextWindowRefused has InvalidMode, BadVersionOrPairing, ConflictingSubject(WindowLocation), ConflictingSetAssociation { first: usize, second: usize }, StartingSetMismatch, AddDropConflict([u8;32]), TargetMismatch, ConflictingPendingSubject(WindowLocation) and IncompatibleOpenWords([u8;32]). WindowLocation distinguishes Request, StartingBasis, CountedWindow, PendingBasis, Closed(usize) and Open. NextWindowNeed<'a,N> has MissingOperand(RequestRole), StartingBasis(StartingRole), PendingBasis(PendingRole), UnresolvedEffect(&'a N::EvidenceSubject) and LaterWindowRealization. RequestRole is Mode, Context, ActorOrCreation, Version, Pairing, Basis, in that order. Reason enums and positions are fixed-size apart from borrowed references and require no diagnostic-string allocation. No resource reason exists (`judg:dwindow:answer`), (`tab:wccheck:precedence`).

**Caveat (Supplied consistency only)** · `cav:wcvalues:basis` Arbitrary opaque fixture values can reach PlanConsistent when their supplied relations agree. The comparison trait and completeness flags are caller-supplied projections, not authentication or an admission certificate. The checker opens no carrier and proves no recognized actor, current view, exact document reading, producer support or isolated activation. Any changed input requires a new call; acquisition and whole-window realization retain their own gate (`gate:dwindow:realization`), (`cav:dwindow:activation`), (`inv:oraclegraph:evidence`).
