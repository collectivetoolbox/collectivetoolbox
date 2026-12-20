# Collective Toolbox: how to use this file

Collective Toolbox is a computing software environment that operates
using graphs, meaning records of concepts and the relationships
between them.

This text tells you how to use this file to interact with Collective
Toolbox.

A Dc document is a sequence of integers. Some are Unicode characters;
others name things, describe structure or specify operations. This
file is part of the System block of the global graph: a dictionary of
those meanings **and the source code that interprets them**. Keeping
the interpreter with the definitions lets a reader rebuild it without
the original application.

For a first run, gather all live `.ctbnbdl` files from one snapshot.
Use any programming language and a WebAssembly (Wasm) engine, or
implement one from the Wasm specification. Build a graph reader, a
small Wasm assembler and a host as below. The graph supplies the
higher-level compilers. Live files alone need not contain earlier
revisions required by historical documents.

Even the "Hi" example needs the active graph query program and the
full compiler bootstrap. The bundler (f1683) can use over 500 MiB
of linear memory. Expect modules with over 500 functions, 1100
globals, 1600 exports and 3200 locals in one function; choose or
configure a Wasm implementation accordingly.

## Bytes to characters

Each file begins with a 29-byte header. The first bundle(s) you
encounter will use the following header:

    43 54 42 4e 42 44 4c 03  44 63 4d 4d 00
    b0 32 7a 84 b7 45 49 2c  b3 9d 77 c2 82 7e 3a 6f

indicating "version 3" format.

You may also find bundle(s) with headers using:

    43 54 42 4e 42 44 4c 04  44 63 4d 4d 00
    d7 e4 f8 3d ff 7d 40 41  82 ce 1a 1a b2 2a f3 ba

indicating "version 4" format.

Read one unsigned integer per character (DcTF). A byte below 128 is
itself. Otherwise count leading one bits `n` (2..7); take `7-n` bits
below the first zero, then append the low six bits of each of `n-1`
continuation bytes (`10xxxxxx`), most significant group first. For
`ff` instead read `10kkkktt`, start with the two `tt` bits and append
`6+k` continuation groups. Use the shortest form, at most 128 bits.
Do not apply Unicode validity checks.

Notation below (decimal, not ASCII digits): `lN` means integer N
itself; `"text"` means its Unicode code points; bare N means
1114112+N (short Dc); `fN` means 2228224+N (format). System node IDs
are 8589934592..12884901887. For example `543 617 l8589934592` is
`f4 90 88 9f f4 90 89 a9 fe 88 80 80 80 80 80`; `f203` is
`f8 88 a0 83 8b`. Brackets mean optional, `*` repetition, `+` one
or more.

    number = 6 f199 [11] digit+ 7
    string = 260 262 264 263 escaped-characters 261

Digits 127..190 mean 0..63, most significant first; 11 negates. In a
string prefix each 255, 261 or 2239 with 255. Remove one escape layer
when reading.

## Characters to graph

Skip any leading Unicode text (such as this guide in the first file)
before `641` or `543`. Read optional `641 ID` (snapshot watermark),
then checksummed sections separated by optional `l10` linefeeds to end
of file:

    section = 543 [1964 prev-digest] content 544 545 digest
    node    = 617 ID body 618 [1941 390 f487 number 391]

`content` is either a `node` or one or more nested `section`s
(ignoring `l10` between sections). ID is one character. Read the
body left to right, applying these rules once, in order:

- On 255, consume the next character (must be 255 or 618) and
  append only that character. Do not interpret it again.
- On 618, end the body.
- On 203 (`f4 90 83 8b`), peek at the next raw byte:
  - In version 3, if that byte is `0x00..=0x04`, read a binary frame
    as below using that byte as the frame type (`0`, `2`, or `3` in
    current bundles; `1` and `4` in older ones); otherwise append 203
    and leave that byte unread.
  - In version 4, if that byte is `0x80..=0x84` (a DcTF continuation
    byte, never a valid character lead byte), read a binary frame as
    below using the low 7 bits as the frame type (`0x80`=0, `0x82`=2,
    `0x83`=3; `0x81`=1, `0x84`=4); otherwise append 203 and leave
    that byte unread.
- Append any other character unchanged.

Thus `255 255 203 299` gives `255 203 299`, not a frame: the next
byte after 203 is `f4`. The optional time is nanoseconds since the
Unix epoch.

Each `digest` (and `prev-digest`) is a type 2 frame with metadata
`f245` and 32 payload bytes: `digest` is the SHA-256 of the original
bytes between its matching 543 and 544, excluding both delimiters
(covering any `1964 prev-digest`, nested sections and time). In an
unsplit bundle chain, each node section after the first carries the
preceding node section's `digest` under `1964`; live files keep each
node's original digests, so gaps occur where inactive nodes were
omitted. Index bodies by ID across files; gaps are normal. Use the
watermark as HEAD, or the greatest ID if absent.

For a frame, consume the type byte after 203, then read the payload
byte count (counts are unsigned 16-byte big-endian integers). Before
the payload read: type 0 or 1, nothing; type 2, metadata byte count
then that many DcTF bytes; type 3 or 4, 32 bytes of payload SHA-256.
Consume exactly the payload length. For graph bodies and pure DcTF
transport replace the frame by:

    203 metadata-characters number(payload length) base64-payload 204

Encode bytes in groups of three, high bits first, as four six-bit
digits 127..190; zero-fill the last group and use 195 for each missing
byte's padding position. This character form has no raw type byte.

To find source, scan nodes newest first, skipping inactive IDs.
Statements `591 replacement old` (supersedes) and `592 subject old`
(retracts) mark `old` inactive. Keep even inactive bodies for raw
reads. For subject S find an active node A with body `584 S P`
(property), trying P = 611, 571, 614 in order. Find `610 A V` (value);
use the newest active match at each step. Read node V. For Wasm source
only, recursively splice in bodies of System IDs, dropping enclosing
`1927 ... 1928` on nested bodies. Copy 2239 and its following
character together without expansion. Reject cycles.

## Wasm source to module

Start with subject 1936, the document execution kernel. Its expanded
source and the modules produced during boot use this grammar:

    module   = 1927 559 275 275 member* 560 1928
    member   = 514 name 312 (number | binary | function) 515
    name     = 270 [type] Unicode-characters 271
    function = 260 262 280 [type | 316] [params] 263 [locals]
               instructions 261
    params   = 310 275 name (312 name)* 311
    locals   = 310 565 type (312 type)* 311

Types `f208 f210 f216 f217 f212` are respectively i32, i64, f32, f64,
v128. The function's first type is its result (316 or missing: none);
parameter names carry types. Number functions and globals separately
from zero in member order before resolving names. Export each by name.
A number defines a mutable global of the name's type (if absent, i32
if it fits, else i64). A binary defines an active data segment and an
immutable i32 global holding its offset. Pack segments consecutively
from byte 32. Export one memory as `memory`, initially enough 64 KiB
pages for the data, at least one.

Translate instruction N to Wasm opcode `N-647` for 647..902. For
903..1158, 1159..1414 and 1415..1926 use prefix `fb`, `fc`, `fd`
respectively and subtract the range's lower bound for the subopcode.
Follow Wasm operand order:

- Read each integer immediate as `number`, not a single character.
  Calls and global accesses may instead give a `name`. Local indices
  count parameters first. Floating constants give bit patterns.
- A block type is 316 (empty), a type or a numeric type index. A
  branch table is `310 element-type numbers-separated-by-312 311` then
  default.
- Loads/stores take three numbers: memory index (zero here), alignment
  exponent, byte offset. Emit only the last two for memory zero.
  Memory size/grow/copy/fill include their memory indices.

Use Wasm binary encodings, not DcTF, in the module: unsigned LEB128
for indices and subopcodes, signed for integer constants. Append a
function `end` at 261. For example `712 6 f199 135 127 7` is
`i32.const 512`.

## Host and first run

Use fresh instances. Exchange headerless character streams in memory.
Bytes 0..15 are four little-endian u32s: input pointer, input byte
length, output pointer, output byte length. Write the snapshot ID
(HEAD initially) as a little-endian u128 at bytes 16..31. Put input
at the next 8-byte boundary at or above 256, the end of static data
and exported `__heap_ptr` if present. Initialize output to the aligned
input end, length zero. Reserve at least 4096 bytes or twice the input
length there, whichever is larger. Grow memory as needed; check bounds
and limit computation and memory across nested calls.

Call `step() -> i32`. Read the output slice: 0 means finished; 1
delivers a frame, then step again; 2 requests a service, reply as
input and step again. Also intercept calls to the exported
`__ctb_capability_yield()` **inside** step. Keep the exported stub
but replace its body with a call to a new `() -> ()` host import
at function index 0. Add one to every original function index,
including numeric calls, `ref.func` and exports, not to type or
table indices (`call_indirect`). Service the output and return to the
suspended caller, not a new step. Place replies aligned above both
buffers and the current heap pointer, update input fields and advance
`__heap_ptr` to the aligned reply end. Stop on traps or `552 ... 553`
errors.

Implement raw graph requests starting with 1961. A result list is
`310` then zero or more items separated by 312, then `311`. Return IDs
ascending.

    1961 641 600               -> 641 HEAD
    1961 617 ID 600 618        -> string(body) or 316 if missing
    1961 617 600 body 618      -> list of IDs with exactly that body
    1961 after number(limit) 310 640 required 311
                               -> list of 617 ID string(body) 618

Last form: take up to min(limit,4096) IDs strictly after `after` (316
starts at the beginning) whose bodies contain every required
character, in any order. `required` is zero or more characters
separated by 312; 255 quotes the next character. Boot makes thousands
of these queries. Index each character to a sorted list of node IDs
and intersect lists rather than scanning all bodies per request.
A `1938 641 P` query prefix restricts reads and watermark to P; never
invent missing history.

For `1940 module string(input)`, expand any System IDs in `module` (as
for Wasm source above), assemble it and run it with the unwrapped
input and these same services. Return `string(output)`. Memoizing pure
`1940` and `1939` results avoids repeating bootstrap calls.

For 1939 (active graph query), run the graph's query program on the
whole request, including 1939 and any pin prefix, and return its
output directly. Build it once using only raw queries. Resolve and
assemble `f1683` (bundler) and `f1680` (compiler) as for 1936.
`f1684` and `f1681` are routines (`2240 ... 2241`), not Wasm
modules. For each, put its format character at R below, feed the
sequence to `f1683`, feed its output to `f1680`, then assemble the
result:

    2192 316 2203 518 316 2576 f203 270 "step" 271
    2205 2576 f203 270 "input" 271 2211 R 2202 316 270 "input" 271
    2212 2204 2193

Pass `264 1939` through `f1684`, `f1681`, `f1683`, `f1680` in that
order. Assemble the resulting query program. Check: `1939 641 600`
returns `641 HEAD`.

Finally run 1936 at HEAD on the document, even if it specifies an
older revision. Try `235 "Hi" l10 236` (hex
`f4 90 83 ab 48 69 0a f4 90 83 ac`). The kernel returns **another Wasm
source module**, not the greeting. Assemble it and run it with empty
input. Expect `48 69 0a` (`Hi` and LF).

## Example implementation

This is an unoptimized implementation (intentionally so, to keep it
readily understandable). Expect things to run on a scale of hours.

