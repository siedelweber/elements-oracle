# Transaction document proposals · `guide:onative:transactions`

**Proposal (The transaction base fields)** · `proposal:onative:transaction-base` Use (`listing:onative:transactions`) with the shared fields of (`proposal:onative:fields`). The base document instantiates (`listing:onative:carrier`) with identity io.github.siedelweber.elementsoracle.native-transaction-base and body checked-transaction-base from (`listing:onative:base-checks`). Native order is version LE4, flag 00, counted inputs, counted outputs and lock-time LE4. An input retains previous transaction bytes, the serialized vout word, prefixed scriptSig and sequence LE4, then issuance exactly when indicated. Check raw vout ffffffff first: this exception denotes neither peg-in nor issuance flags. Otherwise bit 30 is peg-in and bit 31 selects the issuance tuple; preserve the raw word rather than separately encoding stripped index and flags. Issuance retains the 32-byte nonce, the 32-byte entropy, amount and inflation keys in order. An output retains asset, value, nonce and prefixed scriptPubKey. Confidential alternatives reconstruct by joining their native prefix byte and exact payload; point parsing is not a framing check. Empty input or output collections are not rejected merely because the valid-chain leaf-domain argument assumes nonempty ones (`lem:oraclegraph:leaf-domain`). The fixed structural B(k) still needs chain-acceptance coverage evidence under (`proposal:onative:accepted-bytes`); the expected base ID hashes reconstruction including flag 00 (`proposal:onative:naming`). This fixed-position array and explicit-count layout is conditional on (`proposal:oraclegraph:native-shape`); its exact field bytes and correspondence obligations are unchanged, and contract publication admits no concrete implementation.

**Listing (Transaction structures)** · `listing:onative:transactions`

```cddl
issuance = [blinding-nonce: word32, entropy: word32,
            amount: value, inflation-keys: value]
input = [previous-txid: word32, raw-vout: u32-le,
         script-sig: native-blob, sequence: u32-le,
         ? issuance: issuance]
output = [asset: asset, value: value, nonce: nonce,
          script-pubkey: native-blob]
input-list = [count: compact-size, items: [* input]]
output-list = [count: compact-size, items: [* output]]
transaction-base = [version: u32-le, witness-flag: h'00',
                    inputs: input-list, outputs: output-list,
                    lock-time: u32-le]
input-witness = [amount-rangeproof: native-blob,
                 inflation-rangeproof: native-blob,
                 script-witness: stack, pegin-witness: stack]
output-witness = [surjection-proof: native-blob, rangeproof: native-blob]
transaction-full = [version: u32-le, witness-flag: h'00' / h'01',
                    inputs: input-list, outputs: output-list,
                    lock-time: u32-le,
                    ? (input-witnesses: [* input-witness],
                       output-witnesses: [* output-witness])]
```

**Proposal (The full transaction and its witness tail)** · `proposal:onative:full-transaction` The full document instantiates (`listing:onative:carrier`) with identity io.github.siedelweber.elementsoracle.native-transaction and body checked-transaction from (`listing:onative:full-checks`). Flag 00 carries neither witness array; flag 01 carries both, each with the corresponding base collection's length. Native serialization writes every input witness before every output witness, with no extra outer count prefix for either witness array. At least one witness across the two arrays must be nonempty; an input witness is empty only when both proof payloads have zero length and both stacks have zero items, and an output witness only when both proof payloads have zero length. A stack containing one empty item is not an empty stack. Any other flag, incomplete tail or flag 01 with all-empty witnesses is refused, not repaired (`req:oraclegraph:native-fields`). Proofs remain prefixed opaque bytes and peg-in witnesses counted stacks; the fork's proof parser or empty-or-six-item peg-in type does not silently restrict reading. If an operation interprets the six-item peg-in convention, its first three item lengths are 8/32/32 and its amount is LE, but that is not a universal framing assertion (`proposal:onative:accepted-bytes`). The full native hash is the witness transaction ID; base projection replaces the flag with 00 and removes the entire tail. No witness-only change equates two complete instances just because their base IDs agree (`def:oraclegraph:base`), (`proposal:onative:naming`). This fixed-position array and explicit-count layout is conditional on (`proposal:oraclegraph:native-shape`); its exact field bytes and correspondence obligations are unchanged, and contract publication admits no concrete implementation.

**Proposal (Transaction constraint bindings)** · `proposal:onative:transaction-constraints` Bind each contract's own obligations in (`tab:onative:transaction-constraints`) through (`proposal:onative:constraints`), with exact descriptors in (`listing:onative:base-checks`) and (`listing:onative:full-checks`). The base contract contains only its reachable definitions and never names stack or witness types. Both contracts bind confidential alternatives by label-branches on value, asset and nonce; those bindings require unique completed selection without a redundant type-valued unique-alternative. Paths are bracketed zero-based positions, with nested positions separated by commas; a native-blob's payload is at [1] and a counted collection's items are at [1]. Type-scoped paths are relative to each occurrence; body-scoped paths are relative to the selected body, not its declaring map. Presence guards precede access to optional fields. Input and output witness emptiness have different constituent lists: evaluate separate some-over predicates and combine them with or, rather than apply one shape to both types. The full contract accepts neither a manually supplied default witness nor an omitted witness standing for an existing empty witness. The same obligations apply on both directions of (`proposal:onative:correspondence`).

**Table (Transaction obligations)** · `tab:onative:transaction-constraints`

|Scope|Obligation|Vocabulary|
|-----|----------|----------|
|Base and full: every native-blob|prefix at [0] equals byte length at [1]|for-type; extent-length; u8-tagged-le-min|
|Base and full: every input-list and output-list|prefix at [0] equals item count at [1]|for-type; extent-count; u8-tagged-le-min|
|Full only: every stack|prefix at [0] equals item count at [1]|for-type; extent-count; u8-tagged-le-min|
|Base and full: every value, asset and nonce|Unique literal-prefix alternative|label-branches; leading-bytes bindings|
|Base and full: every input|issuance at [4] present iff raw-vout at [1] is not 4294967295 and its bit 31 is set|for-type; eq; bytes-uint LE 4; bytes-bit LE 4; all; not; iff; present|
|Full body|flag at [1] is zero and [5] and [6] are absent, or flag is one and [5] and [6] are present|or; all; eq; bytes-uint LE 1; present; not|
|Full body with tail|count of [5] equals count of [2, 1]; count of [6] equals count of [3, 1]|eq; count|
|Predicate input-nonempty, over [5]|Some member is not empty across proof payloads [0, 1] and [1, 1] and stack items [2, 1] and [3, 1]|some-over; not; composite-empty; bytes-empty; collection-empty|
|Predicate output-nonempty, over [6]|Some member is not empty across proof payloads [0, 1] and [1, 1]|some-over; not; composite-empty; bytes-empty|
|Full body with tail|input-nonempty or output-nonempty holds; neither is required alone|or|

**Listing (Base transaction checks)** · `listing:onative:base-checks`

```cddl
checked-transaction-base = transaction-base .pn transaction-base-checks
transaction-base-checks = ["io.github.siedelweber.pntransport.constraints", 1,
  ["bindings",
    ["label-branches", "value-arm",
      ["type", "value"],
      [
        ["null", ["leading-bytes", h'00']],
        ["explicit", ["leading-bytes", h'01']],
        ["commitment-08", ["leading-bytes", h'08']],
        ["commitment-09", ["leading-bytes", h'09']]
      ]
    ],
    ["label-branches", "asset-arm",
      ["type", "asset"],
      [
        ["null", ["leading-bytes", h'00']],
        ["explicit", ["leading-bytes", h'01']],
        ["commitment-0a", ["leading-bytes", h'0a']],
        ["commitment-0b", ["leading-bytes", h'0b']]
      ]
    ],
    ["label-branches", "nonce-arm",
      ["type", "nonce"],
      [
        ["null", ["leading-bytes", h'00']],
        ["explicit", ["leading-bytes", h'01']],
        ["commitment-02", ["leading-bytes", h'02']],
        ["commitment-03", ["leading-bytes", h'03']]
      ]
    ]
  ],
  ["all",
    ["check", "blob-lengths",
      ["for-type", "native-blob", ["extent-length", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "input-counts",
      ["for-type", "input-list", ["extent-count", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "output-counts",
      ["for-type", "output-list", ["extent-count", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "issuance-presence",
      ["for-type", "input",
        ["iff",
          ["present", [4]],
          ["all",
            ["not", ["eq", ["bytes-uint", [1], "le", 4], 4294967295]],
            ["bytes-bit", [1], "le", 4, 31]
          ]
        ]
      ]
    ]
  ]
]
```

**Listing (Full transaction checks)** · `listing:onative:full-checks`

```cddl
checked-transaction = transaction-full .pn transaction-checks
transaction-checks = ["io.github.siedelweber.pntransport.constraints", 1,
  ["bindings",
    ["label-branches", "value-arm",
      ["type", "value"],
      [
        ["null", ["leading-bytes", h'00']],
        ["explicit", ["leading-bytes", h'01']],
        ["commitment-08", ["leading-bytes", h'08']],
        ["commitment-09", ["leading-bytes", h'09']]
      ]
    ],
    ["label-branches", "asset-arm",
      ["type", "asset"],
      [
        ["null", ["leading-bytes", h'00']],
        ["explicit", ["leading-bytes", h'01']],
        ["commitment-0a", ["leading-bytes", h'0a']],
        ["commitment-0b", ["leading-bytes", h'0b']]
      ]
    ],
    ["label-branches", "nonce-arm",
      ["type", "nonce"],
      [
        ["null", ["leading-bytes", h'00']],
        ["explicit", ["leading-bytes", h'01']],
        ["commitment-02", ["leading-bytes", h'02']],
        ["commitment-03", ["leading-bytes", h'03']]
      ]
    ]
  ],
  ["all",
    ["check", "blob-lengths",
      ["for-type", "native-blob", ["extent-length", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "input-counts",
      ["for-type", "input-list", ["extent-count", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "output-counts",
      ["for-type", "output-list", ["extent-count", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "stack-counts",
      ["for-type", "stack", ["extent-count", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "issuance-presence",
      ["for-type", "input",
        ["iff",
          ["present", [4]],
          ["all",
            ["not", ["eq", ["bytes-uint", [1], "le", 4], 4294967295]],
            ["bytes-bit", [1], "le", 4, 31]
          ]
        ]
      ]
    ],
    ["check", "witness-tail",
      ["or",
        ["all",
          ["eq", ["bytes-uint", [1], "le", 1], 0],
          ["not", ["present", [5]]],
          ["not", ["present", [6]]]
        ],
        ["all",
          ["eq", ["bytes-uint", [1], "le", 1], 1],
          ["present", [5]],
          ["present", [6]],
          ["check", "input-witness-count", ["eq", ["count", [5]], ["count", [2, 1]]]],
          ["check", "output-witness-count", ["eq", ["count", [6]], ["count", [3, 1]]]],
          ["or",
            ["check", "input-nonempty",
              ["some-over",
                [[5]],
                ["not",
                  ["composite-empty",
                    [
                      ["bytes-empty", [0, 1]],
                      ["bytes-empty", [1, 1]],
                      ["collection-empty", [2, 1]],
                      ["collection-empty", [3, 1]]
                    ]
                  ]
                ]
              ]
            ],
            ["check", "output-nonempty",
              ["some-over",
                [[6]],
                ["not", ["composite-empty", [["bytes-empty", [0, 1]], ["bytes-empty", [1, 1]]]]]
              ]
            ]
          ]
        ]
      ]
    ]
  ]
]
```

**Proposal (Outputs borrow their transaction position)** · `proposal:onative:output-view` An output is the checked in-range position of an opened transaction, with borrowed field slices and the parent document's exact instance and contract association. There is no standalone authoritative output document or native output hash in this proposal. Selecting an output cannot replace it by separately supplied equal-looking fields. Views retain the immutable owner under (`proto:oevidence:lifetime`); reconstruction need not materialize a contiguous transaction merely to inspect fields. Name matching, output inspection and inclusion remain separate under (`sig:oevidence:native`) and (`dec:oevidence:ladder`).

**Fact (Transaction encoder and fixture routes)** · `fact:onative:transaction-sources` At rust-elements ac0d3182, src/transaction/mod.rs defines AssetIssuance and its encoding macro (46–74), TxInWitness and its field order (368–378), TxIn::consensus_encode (443), TxIn::consensus_decode (464), TxOutWitness and its order (567–577), TxOut::consensus_encode (643), Transaction::txid (923), wtxid (934), consensus_encode (975) and consensus_decode (1002). Confidential serializers are in src/confidential/value.rs, asset.rs and nonce.rs at their Encodable implementations; proof wrappers are range_proof.rs and surjection_proof.rs. src/transaction/pegin_witness.rs supplies the stricter PeginWitness/PeginData decoder and the LE amount encoder; src/issuance.rs defines AssetBlindingNonce as unrestricted 32-byte data. The typed input decoder rejects null/null flagged issuance, and proof/commitment/nonce decoders parse more than framing. src/encode.rs Vec::consensus_decode and src/transaction/witness.rs also contain allocation bounds; those are not adopted accepted-set restrictions (`proposal:onative:accepted-bytes`). These are source locators, not daemon compatibility evidence.

**Verification (Transaction correspondence controls)** · `verif:onative:transactions` Through the eventual public native boundary, check (`proposal:onative:transaction-base`), (`proposal:onative:full-transaction`) and (`proposal:onative:output-view`) against independent fields and hashes from src/transaction/mod.rs tests transaction, pegin, pegout, issuance and genesis_tx at ac0d3182. The transaction test's first literal has expected displayed txid and wtxid 758f784bdfa89b62c8b882542afb46074d3851a6da997199bcfb7cc6daed3cf2; publish its exact bytes and raw digest as a consumer-hasher vector, keeping display conversion separate. Retain the witness-bearing examples in that test for different full/base preimages. Through the public binding boundary, check two form-conforming full instances with the same base and different witness content: txid checks name their checked base projections, while both complete instances keep their exact bytes and acquisition or preparation associations. Neither complete source is overwritten or deduplicated by txid, and their equal projection causes no uniqueness-conflict panic. Check each full instance through its own wtxid procedure separately, and keep the roles distinct when the no-witness fixture has equal txid and wtxid bytes (`proposal:onative:procedures`). These controls establish representation and binding behavior, not witness validity or daemon acceptance. Exercise asymmetric explicit amounts, all confidential prefixes, every CompactSize transition, coinbase vout, issuance presence and each witness emptiness constituent, including a one-empty-item stack. Contrast framed opaque payload acceptance with stronger operation refusal, subject to independently established chain compatibility; the fork's superfluous_asset_issuance and malformed_pegin tests are parser-difference controls, not automatic expected refusals for our reading. Check both reconstruction laws and the name/association boundary of (`verif:onative:correspondence`). No fixture, seed or typed-parser success proves the complete B(k); the daemon and cap-free evidence in (`open:onative:admission`) remains owed.
