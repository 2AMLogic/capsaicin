# The netlist subset

`capsaicin-netlist` reads the SPICE subset that the linear core needs,
evaluates its parameters the way ngspice does, and refuses everything else
with an error that names file, line and column. This page records what the
subset contains and which behaviours were measured against ngspice-47 on
2026-12-15 and 2026-12-16 (the oracle). Its parameter-expression evaluator
is the workspace's one: `capsaicin-modelcard` reads a library's expressions
with it, so every rule below holds in both crates. Where this crate is
deliberately different, the difference is listed under
[Divergences](#divergences-from-ngspice).

## Elements

| Letter | Form | Notes |
|---|---|---|
| `R` | `Rname n+ n- value [k=v ...]` | parameters: `ac m temp dtemp tc tc1 tc2 l w noisy scale` |
| `L` | `Lname n+ n- value [k=v ...]` | parameters: `ic m temp dtemp l w` |
| `C` | `Cname n+ n- value [k=v ...]` | parameters: `ic m temp dtemp l w` |
| `V` | `Vname n+ n- [dc V] [ac M [P]] [waveform]` | a bare value is the DC value |
| `I` | same as `V` | |
| `K` | `Kname L1 L2 k` | linear coupling between two inductors |
| `E` | `Ename n+ n- nc+ nc- gain` | VCVS |
| `G` | `Gname n+ n- nc+ nc- gain` | VCCS |
| `F` | `Fname n+ n- Vname gain` | CCCS, controlled by the current through `Vname` |
| `H` | `Hname n+ n- Vname gain` | CCVS |
| `X` | `Xname n1 n2 ... subname [k=v ...]` | the last bare word is the subcircuit |

Waveforms: `PULSE(v1 v2 [td [tr [tf [pw [per]]]]])`,
`SIN(vo va [freq [td [theta [phase]]]])` (also `SINE`),
`PWL(t1 v1 t2 v2 ...)` and `EXP(v1 v2 [td1 [tau1 [td2 [tau2]]]])`
(also `EX`). Any other waveform is an error.

Values are numbers with SPICE scale factors, parameter names, or
`{...}` expressions. Resistor model references (`R1 1 2 rmod 1k`),
`poly(...)` controlled sources and `AM`, `SFFM` or file-backed `PWL`
sources are outside the subset and are reported as errors.

## Cards

| Card | Form |
|---|---|
| `.subckt` / `.ends` | `.subckt name n1 n2 ... [param[s]: p=v ...]` ... `.ends [name]` |
| `.param` | `.param name=value ...`, top level and inside `.subckt` |
| `.include` | `.include file`, or `.inc`; a relative path is looked up in the working directory, then beside the deck, then beside the including file |
| `.lib` | `.lib file section`; inside a library, `.lib section` ... `.endl [section]` |
| `.global` | `.global n1 n2 ...` |
| `.ic`, `.nodeset` | `v(node)=value ...` |
| `.temp` | `.temp value` |
| `.option` | `.option a b=c ...`, also `.opt` |
| `.op` | |
| `.dc` | `.dc src start stop step [src2 start2 stop2 step2]` |
| `.ac` | `.ac dec\|oct\|lin points fstart fstop` |
| `.tran` | `.tran tstep tstop [tstart [tmax]] [uic]` |
| `.save` | `.save all v(name) i(name) ...`, see [Saved vectors](#saved-vectors) |
| `.end` | stops the deck |

Every other card (`.model`, `.print`, `.meas`, `.control`, ...)
is `error[unsupported_card]`. Inside a `.subckt` body only elements,
`.param`, `.include`, `.lib` and nested `.subckt` are allowed.

## Lexical rules

* The first line of the top-level file is the title and is never parsed.
  Included files have no title line (measured: an element on the first
  line of an included file is read).
* A line whose first non-blank character is `*` is a comment. `$` and `;`
  start a comment that runs to the end of the line.
* A line starting with `+` continues the previous statement. Blank lines
  and comment-only lines between a statement and its continuation are
  transparent.
* ASCII letters in names are case-insensitive. Parameter declarations and
  references follow ngspice-47 for UTF-8 names. The micro sign `µ` becomes
  `u`, and each byte of any other non-ASCII character becomes `_`. Thus
  `gain_µ` and `gain_u` refer to one parameter, as do `gain_é` and
  `gain___`. The Kelvin sign `K` becomes `___` and remains distinct
  from `k`. Both readers check bare and braced references in
  `tests/probes/parameter_names.sp` and `tests/probes/kelvin_sign.sp`.
  The parser reads numbers, expressions and file names in `.include`,
  `.inc` and `.lib file section` cards as written. The title keeps its case.
* Commas are whitespace. `{...}` is one token holding an expression;
  the braces may nest.
* Numbers: `[digits][.digits][e[+-]digits][letters]`. The letters are a
  scale factor decided by the first letter, and any further letters
  (unit names such as `F` or `ohm`) are ignored:

| Suffix | Factor | Suffix | Factor |
|---|---|---|---|
| `t` | 1e12 | `u`, `µ` | 1e-6 |
| `g` | 1e9 | `n` | 1e-9 |
| `meg` | 1e6 | `p` | 1e-12 |
| `k` | 1e3 | `f` | 1e-15 |
| `mil`, `m` | 1e-3 | `a` | 1e-18 |

The value is `mantissa * factor`, as in ngspice, so `5u` is the double
below 5e-6 that `5.0 * 1e-6` yields. `1e3k` is 1e6: an exponent may be
followed by a suffix. The micro sign `µ` (U+00B5) reads as `u`, as in
ngspice; any other character outside ASCII after the digits is unit text,
so `1kΩ` is 1e3 and both `1μ` (Greek mu) and `1K` (Kelvin sign) give 1.
A digit after the letters ends the number: `1k3` is `1k` then `3`, and an
error, as it is in ngspice.

## Expressions

The grammar inside `{...}` is C-like with these differences, each measured
on ngspice-47:

* `^` (also `**`) is left-associative and binds tighter than unary minus:
  `2^3^2` is 64 and `-2^2` is -4. It raises the magnitude of its base, as
  `pwr` does: `(-4)^0.5` is 2 and `(-4)^3` is 64. `pow` keeps the sign of
  its base, so `pow(-4, 0.5)` is not a number.
* A unary minus is allowed in the exponent, and after an operator `-`
  negates a number, not the expression that follows it. Where a number
  follows directly the two readings agree: `4^-2` is 0.0625 and
  `2^-3+1` is 1.125. Otherwise the operand is taken unnegated and the
  sign waits for the next number outside any bracket opened after it:
  `2^-(3)+1` is 7 (`2^3 + (-1)`), `2^-(3)-1` is 9, `2^-(3)*2` is -16,
  `2^-(3)^2` is 0.015625 and `0 ? 2^-(3) : 3` is -3. The rule holds
  after every operator: `1+-(3)+1` is 3. When the expression, an
  argument or a bracketed group ends while the sign still waits
  (`2^-(3)`, `(2^-(3))`, `min(2^-(3), 1)`), ngspice stops with
  `wrongly determined negation` and this parser reports
  `error[unexpected_token]`. At the start of an expression, and after
  `(`, `{` or `,`, `-` negates what follows it: `-(3)` is -3 and
  `2^(-(3))+1` is 1.125.
* `==` and `!=` bind at the level of `< <= > >=`, all left-associative:
  `0 == 0 > 1` is 0.

Precedence, loosest first: `?:`, `||`, `&&`, `== != < <= > >=`, `+ -`,
`* / %`, unary `- + !`, `^`. The condition of `?:` is true for any
non-zero value. Nothing is short-circuited: both operands of `&&` and
`||` and both branches of `?:` are evaluated, and every identifier of an
expression must be defined, because ngspice refuses `1 ? 2 : nosuch` as it
refuses `0 && nosuch` (measured). Comparisons and boolean operators yield
1 or 0. Arithmetic follows IEEE 754 as ngspice does; a value that reaches
an element as infinity or not-a-number is `error[non_finite_value]`. A
literal too large for a double (`1e400`), bare or inside an expression, is
infinity, so `{1/1e400}` and `q=1e400` with `{1/q}` are 0 (ngspice-47 prints
0 V for both); the model-card reader does the same, and `R1 1 2 1e400` is
`error[non_finite_value]`. A run of minus signs
after `^` is one negation only before a number (`2^--1` is 0.5); before
anything else (`2^--(2)`) it is `error[unexpected_token]`. ngspice-47
refuses `2^--(2)` too (`wrongly determined negation!`), so the refusal
matches the oracle.

Functions ngspice defines: `abs acos acosh asin asinh atan atanh ceil cos
cosh exp floor int ln log log10 max min pow pwr sgn sin sinh sqr sqrt tan
tanh ternary_fcn`. `log` is the natural logarithm, `int` truncates toward
zero, `pwr(x, y)` is `|x|^y`, and `ternary_fcn(c, a, b)` is `a` when
`c` is not zero and `b` otherwise. `max` and `min` take two arguments
and keep the first when either is NaN, as measured on ngspice-47
in `tests/probes/minmax_nan.sp`.
Extensions, which ngspice's `.param` evaluator does not define (it answers
`Undefined parameter`, measured in the default mode and under
`ngbehavior=hsa`): `atan2(y, x)`, `hypot(x, y)`, `inv(x)`, `pwrs(x, y)`,
which keeps the sign of its base, `stp(x)` and `uramp(x)`.
Three-argument `limit(x, lo, hi)` clamps here; ngspice accepts that form
too but treats it as a statistical draw (`limit(5, 0, 3)` printed 8 and 2
on two runs), so it is a divergence, not an undefined parameter.

Statistical functions `agauss(nom, rvar, sigma)`, `aunif(nom, avar)`,
`gauss(rvar)`, `gauss(nom, rvar, sigma)`, `unif(rvar)`, `unif(nom, rvar)`
and `limit(nom, avar)` take their nominal value: `nom`, or 1.0 for the
one-argument `gauss` and `unif`. A draw belongs to a Monte Carlo run, and
[`capsaicin-modelcard`](modelcard.md) is what reports whether a value
depended on one.

The last top-level `.param` assignment to a name supplies its global value.
This applies to aliases as well, even when a reference appears between
the two assignments. Evaluation retries assignments whose dependencies
are still unresolved, so `f1={f2+1}` before `.param f2=10` gives 11.

## Subcircuits and parameters

Expansion ([`expand`](../capsaicin-netlist/src/expand.rs)) turns a deck
into a flat circuit:

1. Top-level `.param` cards are evaluated (see above); the values are the
   global parameters.
2. Every top-level element is emitted with its values evaluated.
3. An `X` instance may set parameters declared in the `.subckt` header
   with `name=value`. Any other name, including one defined only in the
   body, is `error[unknown_parameter]`.
4. The instance's formal parameters and the `.param` cards of its body
   are resolved together, as [described below](#parameters-of-a-call).
5. The instance's formal nodes map to the nodes it connects to. Node `0`
   and `.global` nodes keep their names; every other node of the body is
   prefixed with the instance path, as is every element name: `x1.r1`,
   `x1.x2.n`.
6. `F`/`H` find their sensing voltage source, and `K` its inductors, in
   the instance's own scope first, then in each enclosing instance, then
   at the top level.

### Parameters of a call

An explicit value on the `X` line wins over the last `.param` assignment
to that name in the body, which wins over the formal default. There is an
exception for [definitions that read `temper`](#definitions-that-read-temper).
Repeating a name in the formal list or in the arguments of one `X` line is
`error[duplicate_name]`.

The order of evaluation decides which value an expression reads.

1. Order the header defaults by dependency level. A definition that reads
   no other formal is at level zero. Each other definition is one level
   above the highest it reads. Lower levels come first, with ties kept in
   header order.
2. Append the body assignments, keep the last definition of each name and
   order by level again, now counting dependencies on body parameters too.
   Ties preserve the order from step 1 followed by body order. A cycle in
   either step is `error[undefined_parameter]`, even if a body assignment
   or explicit value would break it later.
3. Substitute explicit values in place. The order of arguments on the
   `X` line does not matter.
4. Move plain numbers such as `5`, `2k` and `{-5}` and certain expressions
   beginning with a number to the front, in reverse order. Evaluate the
   remaining expressions in their existing order.

An expression looks up a name among the parameters of the call bound so
far, then in each enclosing instance from nearest to outermost, then among
the global parameters. A direct self-reference, such as `.param g={g+1}`
or `X1 a s g={g}`, reads `g` from the caller.

With `.param g=7` at the top level, the call `X1 2 s p={g}` gives the
following values.

| Parameters of `s` | `p` | Why |
|---|---|---|
| `p=0 g=5` | 5 | `g` is a plain number |
| `g={2+3} p=0` | 5 | `g` is evaluated before `p` |
| `p=0 g={2+3}` | 7 | `g` is not bound yet, so the caller's is read |
| `g={x} p={y} x=5` with `.param y=3` in the body | 7 | `p` precedes `g` in step 1 and they tie in step 2 |
| `g={x} p={y} x=5 y=3` | 5 | `g` and `p` tie in the header, with `g` first |

Even a default can read the caller. With the same global `g=7` and
`.param g=3` in the body, the default `p={4>g}` gives 0. Step 2 puts
`g` before `p`, then step 4 reverses them. Without a caller's `g` this is
`error[undefined_parameter]`. The equivalent test `p={g<4}` stays after
`g=3` and gives 1.

Step 4 depends on spelling and applies only to ordinary bindings. An
early value starts with a number that has at
most one sign, so `{-5}` and `{+5}` are early but `{+-5}` is not. After
that number, the operators `<`, `>`, `%`, `&&`, `||`, `!` and `?:` can occur.
Parentheses, a trailing space inside the braces, or any of `+`, `-`, `*`,
`/`, `^` and `=` after the number keep the value in place. For example,
`{4>=g}`, `{(4>g)}` and `{4>g }` all use the local `g=3` above. Even
`{(5)}` and `{5 }` stay in place. When printing a deck, the debug printer
keeps the original spelling if rewriting it would change this order or
the substitutions below. If a program has replaced a parsed parameter,
both expansion and the printer use the new value as printed.

#### Definitions that read `temper`

`temper` is ngspice's circuit temperature, but a parameter may have that
name. ngspice defers a header default or body assignment that reads
`temper` directly or through another deferred definition in the same
subcircuit. After ordering the header, it sets these definitions aside.
Where an element uses one, the last deferred definition of that name
takes precedence even over an explicit argument. It reads the final
values of the call. A deferred definition that substitutes itself is
`error[undefined_parameter]`.

A bare name immediately before `==` uses ordinary lookup. Spaces between
the name and `==` make no difference. In `p={temper==3}` this leaves `p`
open to an explicit argument. In `p={(temper)==3}` or `p={3==temper}`,
`p` is deferred. The same distinction applies to indirect references
and to element values. With a global `p=50` and local `p={temper} temper=3`,
`{p==p}` compares 50 with 3, while `{(p)==p}` compares 3 with 3.

These values hold with or without a global `temper`.

| Call | Parameters of `s` | `p` | Why |
|---|---|---|---|
| `X1 2 s` | `p={4>temper} temper=3` | 1 | the local `temper` is read, unlike `g` in `{4>g}` |
| `X1 2 s temper=9` | `p={4>temper} temper=3` | 0 | `temper` itself can be set on the call |
| `X1 2 s p=9` | `p={temper} temper=3` | 3 | the explicit value is ignored |
| `X1 2 s q=5` | `p={q+1} q={temper} temper=3` | 4 | `p` reads `temper` through `q` |
| `X1 2 s p=9` | `p={temper==3} temper=3` | 9 | the bare name precedes `==` |
| `X1 2 s p=9` | `p={(temper)==3} temper=3` | 1 | grouping the name defers the test |

Explicit arguments follow steps 3 and 4. They cannot see deferred
definitions of the call. For example, with a global `p=50`, no global
`temper` and header `p={temper} q=0`, the call `X1 2 s p=9 q={p}` sets
`q` to 50. A source reading only `{q}` works because it never needs the
deferred `p`. Changing the source to `{p}` gives
`error[undefined_parameter]` at `temper`.

#### Nested instances and measurements

Each child sees its parent's resolved parameters, even those written after
the child's `X` line.

These rules were measured on ngspice-47 (2027-01-02). The decks
`subckt_parameter_collisions.sp`, `subckt_parameter_shadowing.sp`,
`subckt_enclosing_params.sp`, `subckt_params.sp` and
`subckt_temper_parameters.sp` in
[`tests/probes`](../capsaicin-netlist/tests/probes) check them.

A subcircuit that instantiates itself is `error[recursive_subcircuit]`.
Nesting is limited to 100 levels of instances and 100 levels of
definitions.

Parameters that affect a device but not its linear value (`m`, `temp`,
`dtemp`, `tc`, `ac`, `noisy`, `l`, `w`) are parsed and kept in the tree
but not applied by `expand`.

## Includes and libraries

`.include` and `.lib` are followed through a `FileResolver`; the default
reads the file system and tests use an in-memory tree. A relative path is
looked up in the working directory first and then in the directory of
every file read so far, the deck's own first, in the order each was first
read. The first candidate that is a file or a directory ends the search.
A file is the one read: a candidate that is there but cannot be read is
`error[io]` for that path and not a reason to read another copy, and when
no candidate exists the error names the copy beside the file that carries
the card. Measured on ngspice-47 (2026-12-16) in its default mode, from a
working directory holding no copy and with the deck given by an absolute
path: the deck reads `lib/corners.sp` with `.lib lib/corners.sp slow` or
`.include lib/corners.sp`, the nested card inside it names `more.sp`, the
copy beside the deck sets `v=3`, the copy beside it in `lib/` sets `v=5`,
and the observable is `v(o)` of `V1 o 0 {v}`.

| Where `more.sp` is | Nested `.include` | Nested `.lib file section` |
|---|---|---|
| Beside the deck only | 3 V | 3 V |
| Beside the including file only | 5 V | 5 V |
| In both directories | 3 V | 3 V |

The rest of the rule was measured the same way through `.include`: a copy
in the working directory was read before any other three files deep, and
a card written in the deck itself found its target there; with `lib/a.sp`
and `lib/sub/b.sp` between the deck and the card, the copies beside the
deck, beside `a.sp` and beside `b.sp` were read in that order; the
directory of a file stayed in the search after that file had been read,
and a directory kept the place of its first read; a copy beside the deck
with mode 000 was an error although the copy in `lib/` was readable; and
a deck-side candidate whose parent is a regular file, or that sits in a
directory that cannot be searched, was passed over for the one in `lib/`.
[`IncludeSearch`](../capsaicin-netlist/src/parser.rs) forms the candidate
paths. The filesystem resolver traverses their components as written.
[`capsaicin-modelcard`](modelcard.md) uses the same candidate order and
describes when it adds directories while reading library sections.

The search stops at a directory candidate. Both card forms report
`error[io]` at the card if the directory cannot be opened for reading.
For a readable directory, `.include` contributes no cards and adds
its parent to the search. A path ending in `/` or `/.` adds the named
directory itself. A `.lib file section` reports
`error[lib_section_not_found]` at the card and names the directory.
The ngspice-47 measurements (2026-12-19) used default mode, a working
directory holding no copy and an absolute path to the deck. The deck
includes `lib/root.sp`, which sets `v=3`, reads `other/seed.sp` to add
`lib/other/` to the search, then reads `models`. The regular file
`lib/other/models` sets `v=5`. The observable is `v(o)` of `V1 o 0 {v}`.

| Last card in `root.sp` | `lib/models/` | ngspice-47 |
|---|---|---|
| `.include models` | an empty directory | 3 V |
| `.include models` | a directory holding a file that sets `v=1` | 3 V |
| `.include models` | mode 000 | exit 1, could not open file |
| `.include models` | absent | 5 V |
| `.lib models tt` | an empty directory | exit 1 |
| `.lib models tt` | mode 000 | exit 1, could not open library file |
| `.lib models tt` | absent | 5 V |

The mode-000 rows ran as an unprivileged user with `lib/` searchable.
For the `.lib` rows `lib/other/models` held section `tt`. With a readable
directory the oracle reported that section `tt` was missing.

With `.include sub/models` followed by `.include more.sp`, the oracle
gave 7 V from `lib/sub/more.sp`. With a competing
`lib/sub/models/more.sp` setting `v=9`, that spelling still gave 7 V.
The spellings `sub/models/` and `sub/models/.` each gave 9 V. With
`sub/models` absent, the first card stopped with `Could not find include
file sub/models`. The tests in `capsaicin-netlist/tests/errors.rs` pin
these results against the file system.

The file name on an `.include`, `.inc` or `.lib` card is read as it is
spelled and keeps its case, as ngspice does on a case-sensitive file
system: a path is not a name. The section name is a name and is matched
without regard to case. Measured on ngspice-47 (2026-12-16) in its
default mode, from a working directory holding no copy, with the deck
given by an absolute path and `v(o)` of `V1 o 0 {v}` the observable: a
deck in `Case/` read `Case/Lib/More.sp` with `.include Lib/More.sp`,
with `.inc ./Lib/../Lib/More.sp` and with `.include` of the absolute
path, and `.lib Lib/Corners.sp TT` read the section headed `.lib tt`,
each for 3 V; the same card written `.include lib/more.sp` stopped with
`Could not find include file lib/more.sp` and exited 1.

`.lib file section` reads only the lines between `.lib section` and the
next `.endl`; a missing section is `error[lib_section_not_found]`. A
`.lib` that names a file but no section is `error[unexpected_token]` at
that card and the file is not read; `.include` reads a whole file.
Measured on ngspice-47 (2026-12-16): in
its default mode the oracle stops on that card with `unimplemented dot
command '.lib'` and exits 1, whether or not the file exists, and so does
`set ngbehavior=hsa`, the mode sky130's `spinit` selects; only the `ps`
and `lt` compatibility modes read the file as `.inc`. An include chain
that revisits a file is `error[include_cycle]`; more than 50 nested
includes, a file over 16 MiB or 64 MiB in total are errors, never a
crash. Included files are inlined in the tree and keep their own name in
error messages and in `Deck::sources`.

Inside a library, a one-word `.lib name` is a section header only where
no section is being read. While the requested section is open, the card
is the same `error[unexpected_token]` as a sectionless `.lib` anywhere
else, reported at its own line of the library file, and nothing after it
is read: a `.lib devices.sp` written inside a section neither closes the
section nor drops the lines that follow it. Measured on ngspice-47 on
2026-12-16, in its default mode and in `set ngbehavior=hsa`: the oracle
stops on that card with `unimplemented dot command '.lib'` and exits 1,
whether or not a file of that name exists and whether or not the deck
uses anything the section defines. The same card in a section that was
not selected is passed over, and sections that follow one another still
resolve each on its own.

The name on the `.endl` is not held against the section. Measured on
ngspice-47 on 2026-12-16: a section closed under another name, or by a
bare `.endl`, loads and runs with neither an error nor a warning, and the
section ends at that `.endl`, so what follows it in the library is not
read. `tests/probes/endl_other_name.sp` holds the deck, and this parser
matches the oracle and accepts the mismatch silently. An `.endl` where no
section is being read is `error[misplaced_endl]`; for one at the top
level or in a file reached by `.include`, ngspice stops with an error as
well.

## Saved vectors

`.save` names the vectors an analysis keeps. The card is read, kept in
the tree as the vectors it was written with, and printed back. Nothing
more happens to it here: no analysis runs, nothing is filtered by it, a
name is checked by nothing, and it changes no matrix. `v(nothere)` parses
like `v(out)`.

Three forms are read, separated by spaces or commas:

| Form | In the tree |
|---|---|
| `all` | every vector of the analysis |
| `v(name)` | the voltage at node `name`; `v(x1.m)` is a node inside an instance, and `v(vdd#branch)` is the current through the voltage source `vdd` |
| `i(name)` | the current through the voltage source `name` |

A name is lowercased like every word. A vector may repeat, `all` may
stand beside the others, and each `.save` card is a statement of its own,
wherever a card is allowed: at the top level, in a file reached by
`.include` or in a library section. Inside a `.subckt` body it is
`error[card_not_allowed_in_subckt]`, like every card there but `.param`.

Every other form on the card is an error at the token that is not
accepted. A word in place of a vector (`out`, `time`, `allv`, `alli`,
`v1#branch`, `@r1[i]`, `2+2`), a `{...}` expression, a card with no
vector, a `v` or `i` without its `(`, an empty name, a comma or a
second `(` inside the parentheses, a token after a closed vector (`)`,
`(`, `*2`, `=1`) and `all(out)` are `error[unexpected_token]`. Another
prefix before the parentheses (`vm(out)`, `p(out)`, `vi(out)`) is
`error[unsupported_syntax]`.

The oracle was measured on ngspice-47 (2026-12-24), in its default mode
with `-b -r` and the raw file's variables other than `time` as the
observable. The deck is `V1 in 0 1`, `R1 in out 1k`, `R2 out 0 1k`,
the card, `.tran 1u 2u`; with `.op` the results are the same.

| Card | ngspice-47 |
|---|---|
| no card, `.save`, `.save all`, `.save allv`, `.save all v(out)`, `.save allv alli` | `v(in) v(out) i(v1)` |
| `.save v(out)`, `.SAVE V(OUT)`, `.save out`, `.save time v(out)`, `.save v(out) v(out)` | `v(out)` |
| `.save v1#branch`, `.save V1#BRANCH`, `.save v(v1#branch)`, `.save i(v1)`, `.save I(V1)` | `i(v1)` |
| `.save alli i(v1)` | `i(v1)` |
| `.save @r1[i]` | `i(@r1[i])` |
| `.save v(out),v(in)`, `.save v(out) , v(in)`, `.save v(out),,v(in)`, `.save , v(out)`, `.save v(out) ,` | `v(out) v(in)`, or `v(out)` where `v(in)` is not named: a comma is whitespace |
| `.save v(in,out)` | `v(in) v(out)` |
| two `.save` cards; `.save v(out)` and `+ v(in)` on a continuation line; a `$` or `;` comment after the card; a `*` comment line before it | the union of the cards |
| `.save vm(out)`, `.save p(out)`, `.save vv(out)`, `.save v(out)*2`, `.save v(out`, `.save v(out))`, `.save v((out)`, `.save all(out)`, `.save v(out)=1` | `v(out)`, accepted silently |
| `.save v(out) v(nothere)` | `v(out)`: the unknown name is dropped silently |
| only `v(nothere)`, `i(r1)`, `alli`, `2+2`, `v()`, `i()`, `v(0)`, `v`, `i`, `v.ou`, `vi(out)`, `v(out)(`, or `v(vdd#branch)` with no source `vdd`, or `v(x1.m)` with no `x1` | exit 1, `no data saved for Transient analysis; analysis not run` |
| `.save v ( out )` | exit 1: the spaces end the vector |
| `.save {v(out)}` | exit 1: `Undefined parameter [v]`, then `fatal error in ngspice` |

So the oracle refuses almost nothing while it reads the card: most of its
refusals are "nothing matched" and come when the analysis starts. The
card is case-insensitive there, as it is here.

Inside a `.subckt` body the oracle honours the card per instance. The
deck is the same with `X1 out sub`, the body `R4 a m 1k`, `R5 m 0 1k`,
and the card inside it:

| Card in the body of `sub` | ngspice-47 |
|---|---|
| `.save v(m)`, `X1` the only instance | `v(x1.m)`, and nothing else |
| `.save v(m)`, instantiated as `X1` and `X2` | `v(x1.m) v(x2.m)` |
| `.save v(m)`, never instantiated | `v(in) v(out) i(v1)`: the card has no effect |
| `.save v(a)`, the formal node, connected to `out` | `v(out)` |
| `.save v(out)`, a node of the level above | exit 1, `no data saved` |
| `.save v(b)` in the body of a subcircuit nested one level deeper, its formal node `b` connected to `m` | `v(x1.m)` |
| `.save all` | `v(in) v(out) v(x1.m) i(v1)` |

At the top level, `.save v(x1.m)` with `X1` an instance saves `v(x1.m)`,
wherever the card stands among the elements and the definitions.

## Errors

Every error prints as `path:line:column: error[kind]: message` with a
1-based line and a character count for the column:

```
deck.sp:12:5: error[unsupported_element]: unsupported element 'm1': element type 'm' is outside the linear subset (r l c v i k e f g h x)
lib/corners.sp:3:1: error[misplaced_endl]: .endl outside a library section
deck.sp:7:11: error[undefined_parameter]: undefined parameter 'r'
```

Nothing unsupported is skipped. The only text that is not parsed is what
follows `.end`.

## Divergences from ngspice

Measured on ngspice-47. Each is either a check this parser adds or a case
where the oracle is inconsistent.

* Unparenthesized `?:` inside the taken branch: `1 ? 0 ? 1 : 2 : 3` is 1
  in ngspice and 2 here (C semantics, the same value ngspice gives for
  `1 ? (0 ? 1 : 2) : 3`).
* `limit(5, 0, 3)` returned 2 in one ngspice run and 8 in another:
  ngspice's `limit` is statistical at any argument count. Here three
  arguments clamp, to 3, and `limit(nom, avar)` with two is the statistical
  function. Neither is in the probe decks.
* `min` and `max` with three arguments give `min(3, -2, 1) = 1` in
  ngspice; here they are an arity error.
* `atan2`, `hypot`, `inv`, `stp`, `uramp` and `pwrs` are extensions:
  ngspice's `.param` evaluator answers `Undefined parameter` to each, and
  so does its behavioural source to all but `uramp`. `gauss(2, 0.1)`,
  `agauss(2, 0.1)` and `aunif(2, 0.1, 3)` are accepted there and are
  errors here: only the documented argument counts are.
* A bare value on an element line is read by another scanner in ngspice:
  `1mil` is 25.4e-6 there, and 1e-3 here as in ngspice's `.param`
  evaluator; `1k3` and `1da` are 1e3 and 1e-18 there. Here a bare `1k3` is
  an error and a bare `1da` is 1, where ngspice prints 1e-18. In a
  `.param` expression ngspice refuses `1k3` too.
* `!-1` is an error in ngspice and `!(-1)`, 0, here. After `^` a run of
  minus signs is one negation in both (`2^- -1`, `2^--1` and `2^- - -1`
  are all 0.5, probe deck `unary.sp`); `sgn` of a not-a-number is -1 in
  both.
* A `;`-comment line between a statement and its `+` continuation ends
  the statement in ngspice; here it is transparent, like a `$` line.
* Nested braces `{2*{3+1}}` are a syntax error in ngspice and group here.
* A `+` after an operator (`1++3`, `2^+3`) is accepted here; ngspice
  rejects it with `Misplaced operator`.
* `param:` (singular) is accepted beside `params:`.
* A call can set only parameters declared in the `.subckt` header. With
  `.subckt s out params: p=1` and `.param q=3` in the body, `X1 z s q=2`
  sets `q` to 2 in ngspice and is `error[unknown_parameter]` here.
* ngspice stops with an error in three cases that expand here: a subcircuit
  that reads a global parameter defined from `temper`, a nested instance
  that reads such a parameter of an enclosing one, and an explicit value
  such as `p={temper+1}` that computes with `temper`, unless the call
  ignores it.
* `R1 1 2 1k 2k` is an error here; ngspice reads `1k` as a model name.
* Unknown dot cards are errors here; ngspice warns on them.
* Include cycles and deep nesting are errors here; ngspice would loop.
* A `.lib file` with no section is an error here, as it is in ngspice's
  default mode; that includes a one-word `.lib` inside the library
  section being read, which does not open a section there. ngspice's `ps`
  and `lt` compatibility modes (`set ngbehavior=ps`, `set
  ngbehavior=lt`) read the file as `.inc`, and a library's `.lib file
  section` the same way, so a library has no sections for them; this
  parser has no compatibility modes.
* `.save` refuses forms ngspice-47 accepts: a bare `.save` and `allv`,
  which save everything there; a bare name in place of a vector (`out` and
  `time v(out)` for `v(out)`, `v1#branch` for `i(v1)`, `@r1[i]` for a
  device current); `v(in,out)`; and the malformed `vm(out)`, `p(out)`,
  `vv(out)`, `v(out`, `v(out))`, `v((out)`, `v(out)*2`, `all(out)` and
  `v(out)=1`, each read there as `v(out)` without a word. `.save` inside
  a `.subckt` body is honoured there, once per instance, and is
  `error[card_not_allowed_in_subckt]` here.
* `.save v(nothere)`, `v(0)`, `i(r1)`, `v(vdd#branch)` with no source
  `vdd` and `v(x1.m)` with no `x1` parse here, because the card is read
  and not applied; ngspice-47 stops with `no data saved` when the
  analysis starts. `v ( out )` is `v(out)` here, as the lexer drops the
  blanks inside every card, and stops the oracle.

## The oracle

The test set is `capsaicin-netlist/tests/decks` (round trip through the
debug printer) and `capsaicin-netlist/tests/probes` (values). Every probe
deck ends in `.op` and names its observable nodes in an `* observe:`
comment. A probe may also take its parameters from a library under
`tests/probes/lib`, named by a path relative to the deck, as
`endl_other_name.sp` does. `tests/probes/update_expected.sh` runs the pinned
oracle, [`tools/oracle/ngspice`](../tools/oracle/README.md), on each probe,
prints the nodes with 15 digits and writes the result to `<deck>.expected`
next to the deck, under a first line naming the ngspice version that printed
them. `tests/probes.rs` compares the DC values this crate evaluates against
those files at a relative tolerance of 1e-12.

`atto.sp`, `mil.sp` and `micro.sp` each probe one input on which the
evaluator of `capsaicin-modelcard` disagreed with this one before the two
became one (`1a`, `1mil`, `1µ`). `capsaicin-modelcard` reads every deck of
the `v(o<id>)` convention as a library and compares each parameter with
the same expected files (`tests/expr_probes.rs` there). `atan2` and
`hypot` were the other two: ngspice has no value for them, so their decks
are beside that test, with what the oracle printed instead.

With `CAPSAICIN_NGSPICE` set, the same test re-derives the files from a
live ngspice and holds them to the committed ones, version line included,
so another ngspice version fails it. From the repository root:

```sh
CAPSAICIN_NGSPICE=tools/oracle/ngspice cargo test -p capsaicin-netlist --test probes -- --ignored
```

CI runs exactly that in `.github/workflows/netlist.yml`, against the
pinned oracle from the cache the Oracle workflow fills.

To re-record after a model change, or with a new ngspice once the pin has
moved:

```sh
./capsaicin-netlist/tests/probes/update_expected.sh
```

`NGSPICE=/path/to/ngspice` names another binary for the generator.

## Fuzzing

`fuzz/fuzz_targets` holds three libFuzzer targets, `lexer`, `parser` and
`expression`, which call the invariant checks in
`capsaicin-netlist/tests/fuzz_check/mod.rs`, a module outside the library
that each target includes by path. CI builds them and runs each for
60 seconds on nightly. On stable, `tests/fuzz_smoke.rs` declares the same
module and runs every check over mutated and vocabulary-generated decks
with a fixed seed, and the deep-nesting inputs that would otherwise
overflow the stack are asserted to be errors.

The parser checks build their parsers with
`fuzz_check::in_memory_parser()`, which resolves `.include` and `.lib`
against a fixed in-memory tree and never the file system: a chain `a` →
`b` → `c`, a library `lib.sp` whose `fast` section includes `a` and whose
`slow` section stands alone, and `loop.sp`, which includes itself. A run
therefore reads the same files on every machine, and a finding reproduces
anywhere. The tree lets the checks reach a successful include, a sectioned
library, the include-depth limit and an include cycle; the smoke test
asserts each outcome on fixed decks, and that a file next to the tests is
still a miss.
