# ADR-002: Tokenizer Design and Special Tokens

- **Status:** Proposed
- **Owner:** UniLLM maintainers
- **Date:** 2026-12-23
- **Task:** TOK-001

## Context

UniLLM needs a deterministic tokenizer that preserves arbitrary UTF-8 input, has a
small and reviewable compatibility contract, and can be versioned independently
from model weights. The handbook's 32K BPE vocabulary is a starting hypothesis,
not an approved model or training-corpus decision. No tokenizer implementation
or approved training corpus exists yet.

## Alternatives

- **Word-level tokenization:** compact for a fixed language/domain, but unseen
  words require fallback behavior and whitespace/punctuation handling becomes
  part of the compatibility contract.
- **Character-level tokenization:** simple and reversible, but sequence lengths
  grow substantially and Unicode normalization/grapheme policy is easy to vary.
- **Unigram/subword tokenization:** supports subword segmentation and established
  serialization ecosystems, but adds a different training and segmentation
  contract than the BPE direction already proposed.
- **Byte-level BPE:** lossless for UTF-8, has no unknown-input path, and gives
  UniLLM an explicit, compact algorithm and artifact contract.

## Decision

Adopt **byte-level BPE without a pre-tokenization regex** as the proposed
canonical tokenizer algorithm. This removes regex/version differences from
segmentation and guarantees that every valid Rust string can be represented.
The precise algorithm and IDs below are the compatibility contract; any
implementation or dependency must conform to it.

### Training and vocabulary

- Start with all 256 one-byte tokens. Count adjacent token-pair occurrences
  across the approved training sequences and repeatedly merge the most frequent
  pair. Treat each manifest record as a separate sequence; never merge across
  record boundaries. Replace selected occurrences left-to-right without
  overlapping them. Stop when the target vocabulary size is reached or no pair
  occurs at least twice.
- Break equal-frequency ties by lexicographic comparison of the pair's left
  token bytes, then its right token bytes. Never depend on hash-map iteration
  order or input file enumeration order.
- To encode, start from the input's byte IDs and repeatedly apply the available
  merge with the lowest merge rank, replacing its occurrences left-to-right
  without overlap. Stop when no ranked pair remains.
- Assign IDs in this fixed order: `<|pad|>` = 0, `<|bos|>` = 1,
  `<|eos|>` = 2; byte tokens = 3 through 258 in byte-value order; learned
  merges = 259 onward in merge order.
- Use 32,000 total entries as the initial target (3 reserved, 256 byte, and up
  to 31,741 learned merges). This target is not a frozen model dimension; a
  corpus that cannot produce enough distinct merges may yield a smaller
  vocabulary.
- A trained vocabulary and ordered merge list are immutable artifacts. Each
  artifact records its format version, normalization policy, complete token/ID
  mapping, merge order, and approved training-manifest identifier and digest.
  Identify the serialized artifact by a cryptographic content digest. Never
  change IDs or merges in place: a changed vocabulary is a new tokenizer
  artifact and requires an explicit model compatibility/retraining decision.
  Serialize artifacts canonically and compute a SHA-256 digest over the
  serialized bytes, excluding any digest field itself.

Tokenizer training must consume only a separately approved, versioned corpus;
this ADR does not approve data or implement corpus loading.

### Normalization and special-token behavior

- Apply no Unicode normalization, case folding, whitespace rewriting, or
  pre-tokenization. Convert the input string directly to UTF-8 bytes before
  segmentation. Decoding concatenates token bytes and reconstructs the original
  string exactly.
- There is no unknown token: all byte values are in the base vocabulary.
- Reserve only `<|pad|>`, `<|bos|>`, and `<|eos|>` in this decision. Plain-text
  encoding does not add any of them automatically and treats their visible
  spellings as ordinary text. Future APIs may emit reserved IDs only through an
  explicit token-aware operation. Padding is a batching concern; BOS/EOS
  insertion is a caller policy. Plain decoding rejects reserved IDs unless a
  caller explicitly selects a special-token rendering policy; never silently
  drop or insert special IDs.
- Chat, tool-call, and other task-specific markers are out of scope and require
  a separate decision before reservation.

## Compatibility contract and tests

The implementation must preserve these cases in golden tests:

1. Encode/decode round-trips empty input, ASCII, repeated whitespace, line
   endings, embedded NUL, composed and decomposed accents, CJK, and emoji
   exactly; composed and decomposed Unicode remain distinct inputs.
2. Every byte value is representable, and arbitrary valid UTF-8 has no
   unknown-token or lossy fallback path.
3. Encoding plain text never inserts special IDs. The literal text
   `<|bos|>` remains ordinary text unless a future explicit token-aware API is
   used; special IDs are not silently inserted or discarded.
4. A tiny fixed artifact has stable golden IDs. With the reserved and byte IDs
   above and merges `a + b -> 259`, then `ab + a -> 260`, encoding `ab` yields
   `[259]`, encoding `aba` yields `[260]`, and decoding `[260]` yields `aba`.
   With no additional merges, `b` is ID 101 and `a` is ID 100.
5. Training the same corpus in different file/input orders yields identical
   token IDs and merge order, including equal-frequency pair ties.
6. Loading and reserializing an artifact preserves its digest and all golden
   encodings. Keep at least one released artifact fixture so future versions
   prove old artifacts remain readable.

These are implementation requirements for TOK-002 and tokenizer training;
TOK-001 records the contract but does not claim that tests or tokenizer code
already exist. Compatibility with SentencePiece, GPT-2, or other external
tokenizer formats is not implied.

## Consequences

- The tokenizer preserves exact UTF-8 text and has predictable behavior without
  Unicode-table or regex-version dependencies.
- Byte-level training may produce less linguistically meaningful segments than
  pre-tokenized BPE; the small-scale prototype should measure vocabulary
  utilization and sequence lengths before training commitments.
- Model artifacts must identify the exact tokenizer artifact digest. Tokenizer
  changes cannot be silently applied to existing weights.
- No tokenizer crate dependency is selected here. An implementation dependency
  may be added only if it conforms to this contract and is validated by the
  compatibility tests.

## Review gate

This ADR is **Proposed** pending maintainer review. Approval authorizes TOK-002
to implement the contract; it does not approve a dataset, freeze model
dimensions, or authorize training.
