# Header document proposals · `guide:onative:headers`

**Proposal (The committed header preimage)** · `proposal:onative:committed-header` Use identity io.github.siedelweber.elementsoracle.native-committed-header with checked-committed-header from (`listing:onative:committed-checks`) as the body of (`listing:onative:carrier`). The five fixed native fields are serialized-version LE4, 32-byte previous-block, 32-byte transaction-root, time LE4 and height LE4; the extension follows without any CBOR framing. Bit 31 of the retained version selects dynamic federation and must agree with the selected extension in (`listing:onative:headers`). A static committed extension contains the prefixed challenge only; a dynamic committed extension contains current and proposed parameters only. Preserve the serialized high bit even though the fork's parsed version strips it. Blockhash hashes this complete committed preimage with (`proposal:onative:naming`), never a full-header serialization with a cleared witness: that serialization still adds an empty solution or signblock-stack count. The form establishes neither signature validity nor an authenticated good-block premise (`alg:oevidence:headers`), (`def:oraclegraph:native-names`). This fixed-position array and explicit-count layout is conditional on (`proposal:oraclegraph:native-shape`); its exact field bytes and correspondence obligations are unchanged, and contract publication admits no concrete implementation.

**Listing (Header fields)** · `listing:onative:headers`

```cddl
params = [h'00'] /
         [h'01', signblock-script: native-blob, witness-limit: u32-le,
                  elided-root: word32] /
         [h'02', signblock-script: native-blob, witness-limit: u32-le,
                  fedpeg-program: native-blob, fedpeg-script: native-blob,
                  extension-space: stack]
committed-extension = [challenge: native-blob] /
                      [current: params, proposed: params]
signed-extension = [challenge: native-blob, solution: native-blob] /
                   [current: params, proposed: params, signblock-witness: stack]
committed-header = [serialized-version: u32-le, previous-block: word32,
                    transaction-root: word32, time: u32-le, height: u32-le,
                    extension: committed-extension]
signed-header = [serialized-version: u32-le, previous-block: word32,
                 transaction-root: word32, time: u32-le, height: u32-le,
                 extension: signed-extension]
```

**Proposal (Signed headers retain the entire instance)** · `proposal:onative:signed-header` Use identity io.github.siedelweber.elementsoracle.native-signed-header with checked-signed-header from (`listing:onative:signed-checks`) as the body of (`listing:onative:carrier`). Static form retains both length-prefixed challenge and solution; dynamic form retains current and proposed parameters followed by the counted stack of length-prefixed signblock witness items. A null parameter contributes native 00 alone; compact contributes 01, script, witness-limit LE4 and 32-byte elided-root; full contributes 02, script, witness-limit LE4, fedpeg program, fedpeg script and counted extension blobs. Scripts and extensions retain exact bytes; parsing them does not execute them or enforce the witness limit. Projecting the signed form to the committed form removes the solution or signblock stack and all its framing, without altering the fixed fields or parameters. The full signed header has no native name; its blockhash binds only that projection. Retain the immutable instance and acquisition/preparation association independently of equal blockhashes (`expl:oraclegraph:unnamed-material`), (`proto:oevidence:lifetime`). A later challenge or production check uses that exact instance and its own stronger evidence, not a byte replacement with the same hash (`proposal:onative:accepted-bytes`). This fixed-position array and explicit-count layout is conditional on (`proposal:oraclegraph:native-shape`); its exact field bytes and correspondence obligations are unchanged, and contract publication admits no concrete implementation.

**Proposal (Header constraint bindings)** · `proposal:onative:header-constraints` Apply the shared blob and collection obligations of (`proposal:onative:constraints`) to every header field and nested parameter. Bind committed-extension alternatives by arity 1 (static) and 2 (dynamic), signed-extension alternatives by arity 2 (static) and 3 (dynamic), and params alternatives by leading literal 00 (null), 01 (compact) and 02 (full). Require unique completed selection at each occurrence, then require bit 31 of serialized-version LE4 at body position [0] to equal selection of the dynamic extension at [5]. Attach (`listing:onative:committed-checks`) and (`listing:onative:signed-checks`) to their respective header types. Paths [0] and [5] are header-local, so the checked signed-header component retains them when nested within inclusion; its nested descriptor is evaluated before the enclosing inclusion descriptor. The branch binding follows structural selection rather than guessing an arm from the version bit. No parameter alternative is converted into another and no empty witness stands for an absent field. These constraints realize (`req:oraclegraph:native-fields`) through (`proposal:onative:correspondence`), while chain compatibility remains (`open:onative:admission`).

**Listing (Committed header checks)** · `listing:onative:committed-checks`

```cddl
checked-committed-header = committed-header .pn committed-header-checks
committed-header-checks = ["io.github.siedelweber.pntransport.constraints", 1,
  ["bindings",
    ["label-branches", "extension",
      ["at", [5]],
      [["static", ["array-arity", 1]], ["dynamic", ["array-arity", 2]]]
    ],
    ["label-branches", "params-arm",
      ["type", "params"],
      [
        ["null", ["leading-bytes", h'00']],
        ["compact", ["leading-bytes", h'01']],
        ["full", ["leading-bytes", h'02']]
      ]
    ]
  ],
  ["all",
    ["check", "blob-lengths",
      ["for-type", "native-blob", ["extent-length", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "stack-counts",
      ["for-type", "stack", ["extent-count", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "version-extension",
      ["iff",
        ["bytes-bit", [0], "le", 4, 31],
        ["eq", ["selected-alternative", "extension"], ["literal", "dynamic"]]
      ]
    ]
  ]
]
```

**Listing (Signed header checks)** · `listing:onative:signed-checks`

```cddl
checked-signed-header = signed-header .pn signed-header-checks
signed-header-checks = ["io.github.siedelweber.pntransport.constraints", 1,
  ["bindings",
    ["label-branches", "extension",
      ["at", [5]],
      [["static", ["array-arity", 2]], ["dynamic", ["array-arity", 3]]]
    ],
    ["label-branches", "params-arm",
      ["type", "params"],
      [
        ["null", ["leading-bytes", h'00']],
        ["compact", ["leading-bytes", h'01']],
        ["full", ["leading-bytes", h'02']]
      ]
    ]
  ],
  ["all",
    ["check", "blob-lengths",
      ["for-type", "native-blob", ["extent-length", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "stack-counts",
      ["for-type", "stack", ["extent-count", ["prefix", "u8-tagged-le-min", [0]], [1]]]
    ],
    ["check", "version-extension",
      ["iff",
        ["bytes-bit", [0], "le", 4, 31],
        ["eq", ["selected-alternative", "extension"], ["literal", "dynamic"]]
      ]
    ]
  ]
]
```

**Proposal (A block is an ordered collection)** · `proposal:onative:block-collection` A complete block remains its signed-header document and ordered full-transaction documents, with exact aggregate framing, not a BlockDoc. Reconstruct the signed header, the minimal CompactSize transaction count and every complete transaction in order. With minimal CompactSize that count has one spelling determined by the complete collection's cardinality; acquisition must first establish that the native count is backed by the complete supplied sequence and that no bytes trail it. A supplied subset is not thereby a complete block scan. Embedded components are checked under their selected contracts; the collection does not create an alternate standalone form or a new native name. The block's native identity remains its header's blockhash and does not by itself establish the ordered transactions' membership. Aggregate reconstruction, count checking and complete consumption are this domain's responsibility over separately checked components; the foundation's single-form correspondence makes no whole-block round-trip claim. This follows (`def:oraclegraph:native`), (`dec:oborder:coverage`) and (`proposal:onative:signed-header`); it chooses no new retention service or consumer storage operation.

**Fact (Header encoder and fixture routes)** · `fact:onative:header-sources` At rust-elements ac0d3182, src/block.rs defines ExtData::consensus_encode (177), BlockHeader::block_hash (229), BlockHeader::consensus_encode (307), BlockHeader::consensus_decode (324) and the Block encoding macro (363). src/dynafed.rs defines FullParams::consensus_encode (199), Params::consensus_encode (610) and Params::consensus_decode (632). The header decoder strips the dynamic bit from its in-memory version; both hash and serializer restore it. The block hash omits signing material and its framing, unlike clear_witness followed by serialization. In src/block.rs tests, SIMPLE_BLOCK is declared at 405 and DYNAFED_BLOCK at 417; block and dynafed_block include static, compact/null and full-parameter controls. These source items ground (`proposal:onative:committed-header`) and (`proposal:onative:signed-header`); they do not prove a daemon's complete accepted set or signature verification.

**Verification (Header and aggregate controls)** · `verif:onative:headers` Through the eventual public native boundary, check both correspondence directions for static and dynamic signed and committed forms, with null, compact and full parameters, nested empty/nonempty extension vectors and asymmetric scalar bytes. Use the independent source fixtures of (`fact:onative:header-sources`): the expected displayed block hashes are 287ca47e8da47eb8c28d870663450bb026922eadb30a1b2f8293e6e9d1ca5322 (static), 4961df970cf12d789383974e6ab439f780d956b5a50162ca9d281362e46c605a (compact with null) and e9a5176b1690a448f76fb691ab4d516e60e13a6e7a49454c62dbf0d611ffcce7 (full parameters). Publish the complete committed preimage bytes and raw SHA256d digest for each of those three fixtures, with the displayed identity and its separate byte-order conversion, under (`proposal:onative:naming`) and (`verif:onative:hash-vectors`) before consumer-hasher admission. Independent extraction must preserve the serialized version and exclude signing fields and their native framing; do not obtain the expected preimage by the adapter being tested or by serializing clear_witness. No calculation is claimed here. Reject mismatched version/extension selection, illegal parameter tags, wrong arities, unbacked counts and trailing fields. Vary only the solution or signblock witness to keep blockhash unchanged while retaining distinct full instances. Through the public binding boundary, check blockhash on each checked committed projection under (`proposal:onative:procedures`); retain both complete signed sources and their original associations without deduplication, substitution or a uniqueness-conflict panic. This variation is a form-and-binding control, not a claim that either signing witness satisfies the chain condition. Check that serializing clear_witness is not the committed preimage. Exercise full block reconstruction with its count and ordered transactions, without inferring complete-scan evidence from a subset. Header form and name success remains separate from challenge verification and good-block authentication (`verif:oevidence:native`), (`verif:onative:correspondence`).
