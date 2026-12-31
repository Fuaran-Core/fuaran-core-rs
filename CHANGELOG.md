# Changelog

Every change to the crate's public API, newest first. Each entry names the Core commit the crate certifies against
(`core-pin.json`), and whether that Core version is released.

## 0.0.7-alpha.1, version held — 2026-12-31 — breaking — a decimal holds at most 4,096 digits, at Core `6973c334` (`0.44.0`, released)

The pin does not move and no vector answer changes. A decimal of more than 4,096 digits, which was computed with, is
refused; the version is held as at D23.6. DECISIONS.md D26.

- `decimal::MAX_DIGITS`, 4,096: the digits of the canonical text. The sign, the point and the zeros the canonical form
  does not write are free, and the lone `0` of `0.5` is a digit.
- Every function of `decimal` answers `None` (`is_canonical` and `is_zero` answer `false`) for a text past the limit, as
  for text that is not decimal, and `add`, `sub`, `mul` and `divide` answer `None` where the exact answer is past it.
  `decimal::is_past_digit_limit` tells a text past the limit from one that is not decimal.
- A column refuses such a cell as it refuses text that is not decimal, naming the limit. A decimal `Sum` past the limit
  is `AggregateOverflow`; the total is judged once, so the order of the rows does not matter.
- A decimal longer than 65,535 digits no longer panics in `compare`, `add`, `sub`, `Cell::compare` or a decimal `Sum`.
- **A host that folds `add` itself** must not keep its total where `add` answers `None`: that drops the row.

## 0.0.7-alpha.1, version held — 2026-12-31 — breaking — a DAG whose nodes do not all drain is a break, at Core `6973c334` (`0.44.0`, released)

The pin does not move and no vector answer changes. A closed enum gains a variant, which is breaking for a host that
matches it exhaustively; the version is held as at D23.6. DECISIONS.md D25.

- `dag::DagBreakReason::Cyclic`, spelled `cyclic history`: `Dag::first_break` answers it once no node fails a check of
  its own, for the smallest id (UTF-16 ordinal) on or below a cycle, with an empty `expected` and, as `got`, that
  node's first parent that never drains either. Until now a cycle whose ids recompute had no break. Nobody can compute
  one under SHA-256, the hash this crate addresses nodes by, so a cyclic DAG still answers a content-id mismatch in
  practice, and the check no longer rests on that.

## 0.0.7-alpha.1, unchanged — 2026-12-27 — breaking in bytes — a float halfway between two shortest texts is written with the even digit, at Core `6973c334` (`0.44.0`, released)

No public item changes, so the version stays `0.0.7-alpha.1` (D11.8), and no vector answer moves. The canonical text of
some floats does move. DECISIONS.md D24.

- `number::format_finite_double` and `number::format_number` write a finite double that lies exactly halfway between two
  shortest digit strings with the even last digit, as the reference does: `1065093477613301.25` is
  `1065093477613301.2`, where it was `1065093477613301.3`. They wrote the upper string on every such tie.
- **Which floats:** exactly 2^52 finite doubles, one in 4,094, change their last digit (from 3 to 2, always). Each has a
  magnitude below 2^51 and is an odd multiple of a power of two from 2^-2 to 2^-25. No integer is one, and no float that
  a decimal of 15 digits or fewer reads to. The text read back is the same float as before.
- **What is made from that text moves with it, for those floats:** the bytes of `json::render_canonical` and
  `json::try_render_canonical`, and so any address, digest, chain link or signature over them; `Cell::token` and the
  keys made from it; the identity of a capability invocation or a read that carries such a number; and
  `decimal::of_float`. A digest stored for such a value by an earlier build does not match one computed now. It now
  matches the reference's.

## 0.0.7-alpha.1, version held — 2026-12-07 — breaking — totality and aliasing refusals, at Core `6973c334` (`0.44.0`, released)

The pin does not move and no vector answer changes. The public API gains items and two closed enums gain a variant,
which is breaking for a host that matches either exhaustively; the version is held at `0.0.7-alpha.1` by the phase's
ruling (the Rust UI host and the program host name it on a path dependency, and both compile unchanged), and the move
D11.8 asks for is owed to the next version act. DECISIONS.md D23.

- `dag::AppendFault::PipeInParentId(String)` (canonical bytes `{"$type":"pipeInParentId","parentId":…}`): a write
  naming a parent id that carries `|` is refused, after the comma's refusal and before the held-parent test. Two
  comma-free parent ids, one holding a `|`, joined to `!|{"kind":"human","id":"x"}`, give the id of a different
  one-parent node.
- `chain::try_append` answers `None` at a full anchor (`seq == u64::MAX`); `chain::append` is it, and panics there
  rather than wrapping the sequence to `0` (`# Panics`). `chain::BreakReason::SequenceExhausted`: `walk` refuses a
  record at `u64::MAX`, after which no anchor exists, where it panicked (debug) or wrapped (release).
- `json::try_render_canonical` and `json::RenderFault` (`#[non_exhaustive]`, one case `NonFiniteFloat { path, token }`):
  the guarded canonical writer, refusing a non-finite number at its path. `render_canonical` is unchanged and
  documented as the unguarded write that spells `Num(NaN)` with the bytes of `Str("NaN")`.
- `number::format_finite_double` writes a non-finite input as the bare round-trip token (`NaN`, `Infinity`,
  `-Infinity`) where it panicked.
- `decimal::truncate_to_i64("-9223372036854775808")` answers `Some(i64::MIN)` where it answered `None`.

## 0.0.7-alpha.1, unchanged — 2026-11-19 — the query declaration leg writes its count line once, at Core `6973c334` (`0.44.0`, released)

The tests and the records change; the public API does not, and no answer or count does. The version stays
`0.0.7-alpha.1` (D11.8: no public item changed). DECISIONS.md D22.

The query declaration leg's line, `queryDeclarationLaws: 107 of 107 vectors (...)`, is now written as one string,
once, through the helper every other leg uses (`answered_by_case` in `tests/common`), so an uncaptured log cannot
carry it in pieces; its text is unchanged. Core's records of this crate that name an older kit (`0.41.0`, `0.43.0`)
stay as they are: by Core's D273 a record moves when a family's vectors or the crate's answers change, not when the
pin moves over unchanged vectors, and the current count of each family is its line in the CI log.

## 0.0.7-alpha.1, unchanged — 2026-11-19 — the tests print each family's count, at Core `6973c334` (`0.44.0`, released)

The tests and the workflow change; the public API does not, and no answer does. The version stays `0.0.7-alpha.1`
(D11.8: no public item changed). DECISIONS.md D21.

Every leg that answers a family prints one line, `<family>: <answered> of <stated> vectors`, and fails when the number
it answered differs from the number the family's manifest row states. A family answered by more than one binary
(`codecRefusals`, `decimal`) prints once, from the binary that reads its row, naming each binary's share. CI runs the
gate uncaptured (`RUST_TEST_NOCAPTURE`), so every family's line reaches its log at exactly 1.85.0 and at stable,
hosted and without `std`; a restamp of Core's adoption records of this crate reads the counts from there. Every count
at this pin equals Core's record.

## 0.0.7-alpha.1, unchanged — 2026-11-19 — at Core `6973c334` (`0.44.0`, released)

Follows Core `6973c334731c5506fe3f844a2f62514fe11ebb61`, version `0.44.0`, **released**: the commit Core's tag
`v0.44.0` names. Previous pin `66ff009e` (`0.44.0`, a draft). No change to the public API or to any answer; the version
stays `0.0.7-alpha.1` (D11.8: no public item changed). DECISIONS.md D20.

**What the crate does not carry of `0.44.0`:** the reference's dispatch holds a resolver's rows to `Table.validate`,
refusing rows it refuses as `ExecutionFailed` in the column layer's words (Core's Phase 692, its D267), and its query
seam settles a pending capture through a verb of its own, `QueryRegistry.settleCaptured` (Core's Phase 695, its D268).
Neither has a twin here: the crate's `QueryRegistry::dispatch` hands back the host's own answer, and the crate holds no
result page, `Deferred` envelope, capture or replay. A host whose resolver answers rows validates them with
`Table::validate` before it answers them. A host of the crate that journals query answers and replays them, or a
vector family from the reference for a captured dispatch, would bring both in (D20.5).

**Certified:** every family the crate answered at the previous pin, with the same counts, at exactly 1.85.0 and at
stable: no vector file moved between the two commits, only the manifests' adoption records. `queryDeclarationLaws` 107
of 107 (`declarationRefused` 46, `admissionFault` 34, `register` 4, `validateParams` 14, `dispatch` 9), `seamRefusals`
143 of 143, `queryGrantLaws` 19, `capabilityLaws` 144, `capabilityDocumentLaws` 18, `capabilityGateLaws` 41.

## 0.0.7-alpha.1 — 2026-11-18 — breaking — the admission gate reads a declaration's embedded table, at Core `66ff009e` (draft)

Follows Core `66ff009ee306b20206d4427a874084e38721f3d0`, version `0.44.0`, a **draft**, not released (a commit on Core's
`main` inside its open `0.44.0` slot; no tag names it). Previous pin `889c869d` (`0.44.0`, a draft). The crate follows
Core's Phase 688 (the reference's D266): the admission gate reads the declaration's source first, and refuses an
embedded table the column layer refuses, so the writer no longer writes a declaration whose table the reader refuses or
reads back as another declaration (a column dropped or added, a column's type or a decimal changed). DECISIONS.md D19.

**What a caller must change:**

- **Match the new case.** `QueryError` gains `IllFormedSource { reason }`, after `OrderNotHonoured`: an exhaustive
  `match` on `QueryError` needs its arm. `reason` is the column layer's sentence (`ColumnError::message` of
  `Table::validate`'s refusal); `describe` says "Refused: the declaration's embedded table is not one the column layer
  accepts: <reason>. Validate the table (Table.validate) before declaring it." On the wire it is the query-error
  document `{"$type":"illFormedSource","reason":…}`, which the seams' reader now reads.
- **Validate an embedded table before declaring it.** `Query::admit`, `QueryRegistry::register` and
  `admission_fault_at` refuse a declaration whose `source` is a `DataSource::Embedded` table `Table::validate` refuses,
  `IllFormedSource` at `source`, BEFORE the parameters: a declaration with such a table and a parameter named twice is
  refused for the table. A declaration `0.0.6-alpha.1` admitted with such a table is refused now; one written under it
  may have been read by another host as another declaration, so a host that stored one validates it. A `Ref` source is
  not read.
- **Expect the normal form on read-back.** A valid table whose columns are not in schema order is admitted as handed
  (`admit` normalises nothing), and its text reads back with the columns in schema order: an admitted declaration reads
  back as the one written, equal up to the column codec's normal form, and that declaration reads back as itself. A
  caller comparing a declaration it built with one it read back builds its table in schema order.

Unchanged: every other public item; the reader's own refusal of a text whose table the column codec refuses
(`OutOfRange` at `source`, before the gate); the dispatch and the result's rows (Core's Phase 692, not at this pin).

**Certified:** `queryDeclarationLaws`, all 107 vectors (`declarationRefused` 46, `admissionFault` 34, `register` 4,
`validateParams` 14, `dispatch` 9), an embedded table stated as data among the gate's inputs; `seamRefusals`, all 143;
`queryGrantLaws` 19 unchanged. Every other family's vectors are byte for byte those of the previous pin, with the same
counts.

**Tests:** `tests/query.rs` pins `IllFormedSource`'s sentence through the gate, `admit` and `register`, beside a
parameter named twice too, and what an admitted embedded table reads back as, in schema order and out of it (D19.4,
D19.6); no assertion retires, since no port-side assertion stated a source's refusal before. The seams leg answers
every vector before it judges and prints its count line.

## 0.0.6-alpha.1 — 2026-11-18 — breaking — only an admitted query declaration is written, keyed or granted, at Core `889c869d` (draft)

Follows Core `889c869d99bb0922577ba64651cee434c757cedf`, version `0.44.0`, a **draft**, not released (a commit on Core's
`main` inside its open `0.44.0` slot; no tag names it). Previous pin `bd1a339f` (`0.43.1`, a draft). The crate follows
Core's Phase 685 (the reference's D264): the declaration's writer, the read's identity and its grant take only a
declaration the admission gate admitted, so the writer no longer turns a `Null` literal the gate refuses into the empty
string, which a string column reads back as another filter; a budget is a positive integer; the predicate's own writer
is the crate's; and the dispatch holds a resolver's unsupported predicate to the declaration's own. DECISIONS.md D18.

**What a caller must change:**

- **Admit before writing, keying or granting.** `Query::admit(q)` is the gate: `Ok(AdmittedQuery)`, or the refusal
  `QueryRegistry::register` would answer for an id it does not hold. `encode` and `encode_json`,
  `invocation_identity`, `write_invocation_identity` and `grant` are methods of `AdmittedQuery` now (they were of
  `Query`), and `Grant::covers_read` takes `&AdmittedQuery`. `q.encode()` becomes `q.admit()?.encode()`.
- **Read through the admitted declaration.** `Query::decode` and `decode_value` are `AdmittedQuery::decode` and
  `AdmittedQuery::decode_value`, answering an `AdmittedQuery`; `QueryRegistry::try_find` answers
  `Option<&AdmittedQuery>` and `enumerate` answers `&[AdmittedQuery]`. Read the declaration with `declaration()`
  (`a.declaration().filter`) or take it with `into_declaration()`. Two admissions of one declaration are equal.
- **Build a budget with `PositiveInt::new(n)`** in place of `Some(n)` (`None` for zero or below) and read it with
  `get()`: `Query::timeout_ms` and `page_size` are `Option<PositiveInt>` (they were `Option<i32>`). A document whose
  `timeoutMs` or `pageSize` is zero or below is refused by the reader, `OutOfRange` at that member, where it was
  admitted.
- **No public writer of a bare predicate.** `ColumnPredicate::to_json` is crate-private; a predicate is written inside
  an admitted declaration's filter. `tag`, `column` and `literal` stay public, as does `SortKey::to_json`.
- **A resolver's `PredicateNotHonoured`** now reaches the caller of `QueryRegistry::dispatch` only when its predicate is
  one of the declaration's filter; any other is answered as `ExecutionFailed` naming the predicate's tag and column
  ("the resolver refused filter '…' on column '…', which the declaration does not hold"), with no recoverable argument.

Unchanged: `register` takes a `Query`; the gates a host writes (`QueryGate<C>`) and the resolver it hands `dispatch` are
written over `&Query`; `resolve`, `validate_params`, `admission_fault_at` and `admission_fault`. The gate does not read
the declaration's source.

**Certified:** `queryDeclarationLaws`, all 97 vectors (`declarationRefused` 46, `admissionFault` 24, `register` 4,
`validateParams` 14, `dispatch` 9), hosted and without `std`; `queryGrantLaws` 19 and `seamRefusals` 142 unchanged.
Every other family reads the same at the new pin but for the kit's version stamp, with the same counts.

**Tests:** `tests/query.rs` no longer pins the reader's refusals at `params`, `resultSchema` and `effect` or the reason
for `-Infinity`, which vectors now pin (D18.8); it pins the dispatch's second arm to the reference's text by file and
line, which no vector reaches (D18.7).

## 0.0.5-alpha.1, unchanged — 2026-11-17 — the query declaration's refusals certified, at Core `bd1a339f` (draft)

Follows Core `bd1a339f17302ab1cd6d6db732ff596fd4eaaaac`, version `0.43.1`, a **draft**, not released (a commit on Core's
`main` inside its open `0.43.1` slot; no tag names it). Previous pin `a9592b7` (`0.43.0`, released). No change to the
public API or to any answer; the version stays `0.0.5-alpha.1` (D11.8: no public item changed). DECISIONS.md D17.

**Certified:** `queryDeclarationLaws` (Core Phase 680, the reference's D263), all 84 vectors, hosted and without `std`:
the declaration reader's refusals on code and path (`declarationRefused`, 36); the admission gate over a declaration
stated as data (`admissionFault`, 21); registration (`register`, 4); argument validation (`validateParams`, 14); the
registry's gated dispatch under the file's gate table, with and without a grant (`dispatch`, 9). Every refusal outside
the reader is compared as its query-error document, read through the seam codec; no sentence is compared. Every family
the crate answered at the previous pin reads the same at the new one but for the kit's version stamp, with the same
counts.

**Tests:** `tests/query.rs` no longer pins a code, a path or an error value that a vector now pins (D17.9 tables each
group against its vectors); it keeps each refusal's sentence and the few codes and values no vector reaches (D17.10).
The readers of a cell, a read's arguments and a gate rule's decision are shared from `tests/common`.

## 0.0.5-alpha.1, unchanged — 2026-11-17 — the gate at exactly the declared minimum, 1.85.0

No change to the public API, to any answer, or to what the crate certifies against (Core `a9592b7`, `0.43.0`,
released); the version stays `0.0.5-alpha.1` (D11.8: the declared minimum did not rise). DECISIONS.md D16.

**Checked:** `rust-version = "1.85"` is now checked at exactly 1.85.0, the version it admits, rather than at 1.85.1, to
which rustup resolves the name `1.85`. At rustc 1.85.0 the crate builds with every feature, without `std` and for
`thumbv7em-none-eabihf`, and passes every test, the conformance legs and the allocation table among them, in debug and
in release, hosted and without `std`. The declared minimum stays `1.85`.

**Gate:** CI's minimum job installs the floor read from `Cargo.toml` (a missing patch component read as `.0`) and fails
unless the compiler that ran its legs reports exactly that version. `run.ps1` chooses the minimum's toolchain by the
version its compiler reports, not by its name; when the floor is missing it names `1.85.0` in the remedy, and when only
another patch of 1.85 is installed it runs the legs there and says they are not the minimum.

## 0.0.5-alpha.1, unchanged — 2026-11-17 — the gate at the declared minimum Rust version

No change to the public API, to any answer, or to what the crate certifies against (Core `a9592b7`, `0.43.0`,
released); the version stays `0.0.5-alpha.1` (D11.8: the declared minimum did not rise). DECISIONS.md D15.

**Checked:** the declared minimum, `rust-version = "1.85"` (rustc 1.85.1), is now run by the gate. At it the crate
builds with every feature, without `std` and for `thumbv7em-none-eabihf`, and passes every test, the conformance legs
and the allocation table among them, in debug and in release, hosted and without `std`. CI runs a job at the minimum,
read from `Cargo.toml`, beside the job at stable. The format check and the lints run at stable only: the clippy of 1.85
raises four lints that stable's does not.

**Gate:** `run.ps1` runs the minimum's legs through rustup when that toolchain is installed and names it as missing,
with the commands that install it, when it is not (`-MinimumOnly`, `-SkipMinimum`). The allocation table now runs in
release as well as in debug, on both profiles, printing every row.

## 0.0.5-alpha.1 — 2026-11-16 — breaking

Follows Core `a9592b7ff6ab7ed7d2e9ba83bbe6b13e163ce35e`, version `0.43.0`, **released** (the commit tagged `v0.43.0`; the
pin does not move). The crate gains the query declaration of Core's Phase 46 and 398 with the query registry's grant of
Phase 651 (the reference's D261), and answers `queryGrantLaws`. DECISIONS.md D14 records the design, its alternatives
and the measured costs.

**Breaking:**

- `PolicyGate<C>` is now `PolicyGate<C, D = Capability, A = [(String, String)]>`, the gate over a declaration `D` and
  its argument list `A`; at its defaults it is the capability gate it was. `PolicyGate::new` and `ignoring_context`
  take a closure over `&D` and `&A`, so a closure whose declaration parameter is unannotated, built where nothing fixes
  its type (`let g = PolicyGate::new("p", |_: &u8, c, _| … c.id …)`, then `with_gate(g)`), no longer infers (`E0282`):
  annotate the parameter (`c: &Capability`) or build the gate where it is passed. A gate passed straight to
  `with_gate`, or built where its type is declared, is unchanged.

**Added:**

- The module `query`: `Query`, `QueryParam`, `ColumnPredicate`, `SortDirection` and `SortKey` as plain data;
  `Query::decode` (the lenient declaration reader, the filter and the order read through the seams' reader) and
  `Query::encode` (the canonical text); `Query::admission_fault_at` and `admission_fault`, the admission gate the
  reader and the registry run; `Query::validate_params`; the read's identity (`invocation_identity`,
  `write_invocation_identity`) and its grant (`Query::grant`); `QueryError`, the reference's closed union with
  `describe`; and `QueryRegistry<C = ()>` with `QueryGate<C>`, the capability registry's twin in every verb it carries
  (`register`, `try_find`, `enumerate`, `ids`, `unregister`, `with_gate`, `gates`, `resolve`, `decide_named`,
  `dispatch`, `under`).
- `Grant::covers_read`: whether a grant is for exactly a read, compared with the identity as it is written.

**Behaviour:** a read's grant is decided by the function the capability registry decides by (the gates' join, the
first gate of the most refusing rank, a `NeedsApproval` lifted only by a grant for exactly the read), so one function
decides at both registries. The read's identity is the query id, the filter's and the order's canonical text, then each
binding's name, cell tag and payload in name order, with no hash; a cell is identified by its tag, and no page token is
in it, so a grant covers every page of the read. Nothing the capability registry decides, keys or spells changed.

**Allocation:** the zero-allocation table of `0.0.3-alpha.1` holds for every row, and a read's decision, dispatch and
grant check at the query registry are zero too, for a filtered read as for one without, because the registry renders a
query's filter and order text when it registers it. Asked of a declaration alone, a filtered read's identity renders
that text. Measured in D14.8.

**Certification:** `queryGrantLaws` 19 of 19 (`invocationIdentity` 11, `grantCovers` 8), on the standard profile and
again without `std`; `capabilityLaws` 144, `capabilityDocumentLaws` 18 and `capabilityGateLaws` 41 unchanged; every
other family the crate answered before, unchanged. Core emits no vector for the declaration reader's or the admission
gate's refusals; `tests/query.rs` pins each to the reference's text at the pin. `identity` stays named and unanswered
(D14.7), as does `encodingProfile` (D8).

## 0.0.4-alpha.1 — 2026-11-16 — breaking

Follows Core `a9592b7ff6ab7ed7d2e9ba83bbe6b13e163ce35e`, version `0.43.0`, **released** (the commit tagged `v0.43.0`;
the previous pin was the `0.43.0` draft at `c7d3013`). The value spaces gain the document space of Core's Phase 644.
DECISIONS.md D13 records the design, the families the crate answers and does not at this commit, and the measured
costs.

**Breaking:**

- `ValueSpace` gains the case `Document(Option<String>)`: a well-formed JSON document, of the named type when one is
  given (the name is carried and compared, never interpreted). `ValueSpace` is not `#[non_exhaustive]`, so an
  exhaustive `match` over it no longer compiles until it handles the case.

**Added:**

- `capability::document_of`: a document argument's one spelling, its cross-host canonical text, or `None` for a
  string that is no document.
- A document space on the wire: `{"$type":"document"}` with an optional `documentType`, read and written by the space
  codec, the declaration codec, the declared result and the pipeline seam (a node may declare a document output).

**Behaviour of the new case:** a string lies in a document space when the strict reader reads it and it holds no
`null` (so no repeated member, no ill-formed string and no number a finite double cannot spell); one that does not is
`ArgOutOfSpace`, described as "a document: well-formed JSON". The capture key, the identity and a grant's coverage
write a document argument as its canonical text, so two spellings of one document are one key and one grant. In the
relation the documents are a family of their own. Nothing any other space decides, keys or spells changed.

**Allocation:** the zero-allocation table of `0.0.3-alpha.1` holds for every row. A document argument allocates to be
read, in validation and in a grant's check, in proportion to the document; measured in D13.8.

**Certification:** `capabilityDocumentLaws` 18 of 18, `capabilityLaws` 144 and `capabilityGateLaws` 41, each on the
standard profile and again without `std`; every other family the crate answered before, unchanged. `queryGrantLaws`
(the identity of a query read and its grant) is not answered: the crate holds no query declaration (D13.5).
`tests/families.rs` names every family the pinned Core emits as answered or not, with the reason.

## 0.0.3-alpha.1 — 2026-11-14 — breaking

Follows Core `c7d3013cfed62f2a03c2651098b5440b9ff8abcf`, version `0.43.0`, which is a **draft and not yet released**
(the pin did not move). The capability decision path allocates nothing once the registry is built: `decide_named` and
`dispatch`, allowed, needing approval, granted, parked or denied, held at zero allocations by `tests/capability_alloc.rs`
on the embedded profile and the hosted one. Nothing a gate decides, a grant covers or the identity holds changed.
DECISIONS.md D12 records the design and its measured costs.

**Breaking:**

- `CapabilityRegistry::decide_named` answers the deciding gate's name borrowed from the registry:
  `Result<(&str, PolicyDecision), InvokeError>` (was `(String, PolicyDecision)`).
- `PolicyDecision::Deny` carries shared text: `message: Arc<str>`, `alternatives: Arc<[Arc<str>]>` (were `String` and
  `Vec<String>`). `PolicyDecision::deny` takes `impl Into<Arc<str>>`, and `deny_with` takes that and
  `impl Into<Arc<[Arc<str>]>>` (a `Vec<Arc<str>>` or an array of them). A gate that builds its guidance once and clones
  it into each denial allocates nothing when it denies.
- `InvokeError::PolicyRefused` carries `policy: Arc<str>`, `reason: Arc<str>`, `allowed: Arc<[Arc<str>]>`, and
  `InvokeError::ApprovalRequired` carries `policy: Arc<str>`: the gate's own name and guidance, shared, not copied.
- `PolicyGate::new` and `PolicyGate::ignoring_context` take the name as `impl Into<Arc<str>>`; a `&str` or a `String`
  still converts.

**Added:**

- `Capability::write_invocation_identity`: the invocation's identity written through a `core::fmt::Write`, building
  nothing, for a host that writes it into a buffer of its own.
- `Grant::covers_invocation`: whether a grant covers an invocation, compared with the identity as it is written, which
  is what a dispatch now asks.

**Changed, with no change to any answer:** `ValueSpace::validate` and argument validation decide membership on the
value, without spelling it, and build a refusal only when they answer one; `invocation_identity` allocates exactly its
answer; `invocation_key` writes the same fields. A tree argument's membership still reads its document (D12.2).

**Certification:** unchanged counts: `capabilityLaws` 144 and `capabilityGateLaws` 41, each on the standard profile and
again without `std`, the identity and a grant's coverage now answered in the written forms and asserted equal to the
built ones.

## 0.0.2-alpha.1 — 2026-11-14 — breaking

Follows Core `c7d3013cfed62f2a03c2651098b5440b9ff8abcf`, version `0.43.0`, which is a **draft and not yet released**
(Core Phases 638, 642 and 650; the reference's D249, D253 and D255). DECISIONS.md D11 records the design.

**Breaking:**

- `Capability` gains `result: Returns` (what it answers: `Returns::Nothing` or `Returns::Value(space)`), and
  `Capability::new` takes it as its fourth argument. A declaration's wire document carries the member `result`; the
  reader refuses one without it (`MissingField` at `result`) or with an ill-formed one (`OutOfRange` at `result`).
- `admission_of` takes the declared result.
- `DeclarationFault` gains `EmptyResult` and `NonFiniteResult`; a `match` over it must cover them.
- `CapabilityRegistry` is generic over its decision context, `CapabilityRegistry<C = ()>`; `CapabilityRegistry::new()`
  is the registry at `()`, and `CapabilityRegistry::empty()` builds one for any context type. It no longer derives
  `PartialEq` structurally: two registries are equal when they hold the same capabilities and the same gates (by name
  and by identity of the decision function).

**Added:**

- The gate: `PolicyDecision`, `PolicyGate<C>` (`new`, `ignoring_context`), `CapabilityRegistry::with_gate`, `gates`,
  `decide_named`, `dispatch` and `under`.
- The grant: `Grant` (`of_invocation`, `invocation`, `covers`), `Capability::invocation_identity` (the invocation's
  injective identity, no hash taken) and `Capability::grant`.
- The pipeline type check: `CapabilityPipeline` (`decode`, `type_check`), `PipelineNode`, `ArgSource`, `PipelineError`,
  and `ValueSpace::subsumes`.
- `result_of` and `result_to_json`, the declared result's reader and writer.

**Certification:** `capabilityLaws` 144 vectors (was 72) and the new `capabilityGateLaws` 41 vectors, each on the
standard profile and again without `std`; `seamRefusals` 142 (was 138), `skeletonDag` 12 (was 11), `skeletonMerge` 13
(was 12).

## 0.0.1-alpha.1

The first certification (DECISIONS.md D1 to D10).
