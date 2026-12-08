# Compare supplied selection grounds · `guide:sccheck:core`

**Rule (Presence before support before agreement)** · `rule:sccheck:order` Implement the sequence of (`sig:omutation:selection`): “Check complete required roles, then support and subject agreement”. The table refines that order, including replacement comparison after agreement of the proposed selection. No opaque equality runs before the presence pass finishes. A missing later role therefore precedes an earlier supplied contradiction or Unsupported report. PendingOrigin is an outcome only after all applicable checks, not an early escape (`tab:sccheck:precedence`).

**Table (Answer precedence)** · `tab:sccheck:precedence`

|Order|Check|First answer on failure|
|-----|-----|-----------------------|
|1|Intent values in Genesis, Marker, Burn, Configuration, Interpretation, Constants, Premises, ReadingProfile, RecordRecipe, NamingRecipe order|Need Missing(Intent, role)|
|2|Support projection, then its interpretation|Need Missing(Support, Support or Interpretation)|
|3|Applicability projection, then claim, applicability and premise_account, then its eight Claim values in row 1 order|Need Missing(Applicability, corresponding role)|
|4|Scope association, then its values in row 1 order|Need Missing(Scope, corresponding role)|
|5|Replacement original association, then its values in row 1 order; Initial skips this row|Need Missing(Original, corresponding role)|
|6|Supplied support status|Need Unsupported(reported role)|
|7|Support interpretation equals intended interpretation|Refused ConflictingSubject(Support, Interpretation)|
|8|Claim variant agrees with its own projected marker, then the eight Claim values equal the intended values in row 1 order|Refused ConflictingSubject(Applicability, Marker or first unequal role)|
|9|Proposed scope variant agrees with its own marker variant, then projected values equal intended values in row 1 order|Refused ConflictingSubject(Scope, Marker or first unequal role)|
|10|Original scope variant agrees with its own marker variant|Refused ConflictingSubject(Original, Marker)|
|11|Both scopes Complete, equal scope values but unequal meanings|Refused RebindingScope|
|12|Both scopes Complete, equal meanings but unequal scope values|Refused ConflictingSubject(Scope, Scope)|
|13|Proposed PendingOrigin; otherwise Complete|PendingOrigin; otherwise SelectionConsistent|

**Algorithm (Presence and comparisons)** · `alg:sccheck:compare` Presence follows the table exactly; absent nested projections yield their named role before inspecting their fields. Compare BlockHash and NativeAsset with their existing complete equality and opaque roles with the methods of (`def:scvalues:native`). Marker variants disagree unless both are Selected with equal assets or both PendingOrigin with equal intentions. Compare the values individually without collecting them: eight for the claim association, all ten for each scope association. Original values are required but not compared to the new applicability or support: a replacement can intentionally select different meaning and need not make its old interpretation executable again (`rule:omutation:selection`), (`dec:composition:earlier-reading`).

**Algorithm (Replacement without rebinding)** · `alg:sccheck:replacement` After the proposed associations agree, validate the original association's own marker variant. For two Complete associations compare all ten meaning roles, then the complete Scope values. Equal Scope with different meaning refuses rebinding; different Scope with equal meaning contradicts the supplied association because Scope identifies that meaning. Different meanings and different scopes are consistent, as are equal meanings and equal scopes. A pending association has no Scope to compare; retain both original and proposed intentions without creating one or declaring any original version obsolete. Neither result clears stops or changes retained state (`def:oraclegraph:scope`), (`def:ostate:scope-bytes`), (`rule:omutation:selection`), (`alg:ostate:resume`).

**Requirement (Borrow without allocating)** · `req:scverify:allocation` This cut owns no collection, copied native value, encoded scope, formatted diagnostic or growing buffer. Use fixed-size tags and references, direct field comparisons and no recursive descent into opaque values. Inspect every call path to establish that property; the adapter owns its equality implementation. If implementation introduces a necessary owned copy, reserve its destination through elements-oracle::storage::reserve_exact for a known extent or reserve for unknown private appends, including nested copies, before writing, and route failure or unrepresentable size to the panic “unable to allocate more memory”. In that case add a public-call reservation-failure test after private progress with no returned answer or mutation; do not introduce a buffer merely to test failure. No partial answer is installed (`req:omutation:storage`), (`req:oborder:allocation`), (`req:oborder:traversal`).

**Verification (Public-call confidence)** · `verif:scverify:cases` Use a fixture with distinct opaque roles and complete equalities, a complete proposed selection and two distinct original scopes. Exercise the cases in the table through check_selection and inspect its retained intent and basis by reference identity. At each precedence boundary where faults can coexist, combine the earlier fault with a later one, including a missing original role with Unsupported and a pending proposed marker with an applicability contradiction; exercise the mutually exclusive replacement conflicts separately. Instrument comparisons to show none is called on a missing-role answer. A second adapter with opaque roles lacking Eq, Clone and Debug checks that borrowing introduces no unnecessary bounds. These cases realize (`verif:omutation:boundaries`) without executing the held services of (`recall:scguide:holds`).

**Table (Focused cases)** · `tab:scverify:cases`

|Case|Observation|
|----|-----------|
|Each absent role in rows 1–5, with a later fault|First Missing location and role; no equality calls|
|Unsupported report plus contradictory interpretation|Unsupported before subject comparison|
|One differing role at each proposed association, with a later association or the original also faulty|Exact ConflictingSubject location and role of the earlier fault|
|Complete association with pending marker; pending association with selected marker|ConflictingSubject at Marker|
|Original whose scope variant contradicts its own marker, with a rebinding proposed scope too|ConflictingSubject(Original, Marker)|
|Unchanged meaning and equal scope; changed meaning and distinct scope|SelectionConsistent; retained original untouched|
|Changed meaning with equal scope|RebindingScope|
|Equal meaning with unequal scope|ConflictingSubject(Scope, Scope)|
|Pending proposed Origin with consistent supplied basis|PendingOrigin; no complete Scope in its association|
|Pending original and complete proposed; complete original and pending proposed|No fabricated scope; original retained|
|Changed proof account or applicability with unchanged scope meaning|No forced new scope; supplied grounds retained|
|Constants derived from a contract, otherwise consistent|Only supplied consistency; no authentication or readiness|

**Caveat (No proof from fixture success)** · `cav:scverify:limits` Fixture equality establishes the call's comparison and precedence, not faithful native projection, policy support, evidence validity or deployment identity. No admission boolean, successful derivation or constructed fixture may turn SelectionConsistent into establishment. Runtime assertions, if added, need their own adopted invariant citation; the guide requires no new assertion or invariant (`cav:practice:mock-evidence`), (`rule:practice:assertion-labels`), (`cav:scvalues:authority`).
