# owo_lang

`owo_lang` is a meme programming language project I made for fun a while ago.

It is intentionally weird, intentionally over-styled, and not meant as a production language. It is a small Rust interpreter with custom syntax (`fortnight`, `forgor`, `GimmeThat`, `ASS[...]`, etc.) and a bunch of built-in meme-y methods.

## What This Repo Is

- A Rust interpreter for `.owo` scripts.
- A playground language with globals, functions, structs, arrays, bubbles, path helpers, and simple modules.
- A toy language where readability is secondary to fun.

## Project Status

- This is a hobby/meme language, not a stable spec.
- Syntax and behavior are opinionated and quirky by design.
- Error messages are decent but still evolving.

## Build And Run

## Requirements

- Rust toolchain (Cargo)

## Build

```bash
cargo build
```

## Run One Script

```bash
cargo run -- path/to/file.owo
```

If the script starts with `SOURCE.SCRIPT.EXECUTION(...)`, that header is ignored in single-file mode.

## Auto-Run Scripts From `owo/`

```bash
cargo run
```

When no file path is passed, the interpreter scans `owo/*.owo` and looks for this first-line header:

```txt
SOURCE.SCRIPT.EXECUTION("YES|NO")[order]
```

- `YES`: script joins execution set.
- `NO`: script is not executed directly.
- `order`: integer sort key for execution set.

## Minimal Program

```txt
SOURCE.SCRIPT.EXECUTION("YES")[1]

fortnight NULL pub let day MASTER main {
    soutn("hello from owo")
}
```

## Language Overview

## Function Declaration

```txt
fortnight <ReturnType> <pub|notPub> let <day|midday|night|midnight> [MASTER] <name> {
    ...
}
```

Example:

```txt
fortnight NULL pub let day MASTER main {
    soutn("hai")
}
```

## Execution Model

- Exactly one `MASTER` function must exist across the merged run.
- Execution order:
1. `MASTER`
2. all `day` functions (non-master)
3. all `midday` functions (non-master)
- `night` and `midnight` run only when explicitly called.
- `midnight` functions swallow runtime errors and return `NULL` on failure.

## Visibility

- `pub` / `notPub` exist for function and struct member declarations.
- Struct `notPub` fields/methods are only accessible from methods of the same struct.

## Types

Built-in declared types:

- `NUMNUM` (integer)
- `FLOWTING` (floating point)
- `SMOL` (byte, 0..255)
- `LOTSOFCHARS` (string)
- `BOOL`
- `NULL`
- `BUBBLE`
- Custom struct names (`MyStruct`)
- Special custom-like types used by constructors/runtime: `PATH`, `Connection`

## Literals

- Int: `123`
- Float: `1.25`
- String: `"text"`
- Bool: `true` / `false`

## Variables

Declaration:

```txt
varav TYPE name $ expr
varvar TYPE name $ expr
```

Both `varav` and `varvar` are accepted.

Local-only variable:

```txt
varav lonely NUMNUM localCounter $ 1
```

Plain assignment to an existing variable:

```txt
name $ expr
```

If the variable does not already exist, assignment is a runtime error.

## Scope Rules

- Normal variable declarations are global.
- `lonely` declarations are local to the current function call.
- Reassignment updates the nearest existing scope for that name.

## Expressions And Operators

Supported arithmetic/comparison operators:

- `+ - * /`
- `> < >= <= == !=`

Notes:

- Unary `-` and unary `+` are supported.
- Int division in core expressions (`a / b`) returns float.
- String concatenation works with `+` only for string + string.

## Printing

- `soutn "text"`
- `soutn(expr)`
- `print` is an alias of `soutn`.

For `soutn(expr)` / `print(expr)`, closing `)` is required.

## Function Calls

Two forms:

- `call foo`
- `foo()`

Current limitation: function arguments are not supported.

## Control Flow

## If / Else If / Else

```txt
IfThis cond ThenThat {
    ...
}
nevermind IfThis otherCond ThenThat {
    ...
}
nevermind {
    ...
}
```

## While

```txt
loop condition daloop {
    ...
}
```

## For

```txt
forgor (init , condition , increment) daloop {
    ...
}
```

`init` and `increment` can be:

- empty
- variable declaration
- assignment
- expression statement

## For-Each

```txt
ForEvery varav TYPE item IN arr daloop {
    ...
}
```

Array keys are iterated in ascending numeric order.

## Switch

```txt
Simelar target {
    "case" -> { ... }
    42 -> { ... }
    lascht -> { ... }
}
```

Comparable case types:

- numeric (`NUMNUM`/`FLOWTING`/`SMOL`)
- `LOTSOFCHARS`
- `BOOL`

## Loop Control

- `iAmOut` = break
- `NahNextOne` = continue

## Error Handling

## Try/Catch Style

```txt
fuckAround {
    ...
}
findOut IfThis condition ThenThat {
    ...
}
findOut {
    ...
}
```

- At least one `findOut` block is required.
- First matching handler runs.
- No error object is exposed to handler code.

## Swallow Fallback

```txt
expr.swollow(fallbackExpr)
```

If `expr` errors, fallback is evaluated.

## Constructors (`ASS[...]`)

- Array: `ASS[ARARARY]`
- Bubble: `ASS[BUBBLE]`
- Struct instance: `ASS[StructName]`
- Path: `ASS[PATH]("some/path")`
- Connection: `ASS[Connection]("functionName")`

## Collections

## ARRAY (`ASS[ARARARY]`)

Indexing:

```txt
arr[5] $ 99
soutn(arr[5])
```

Methods:

- `arr.GatherStuff(key)`
- `arr.push(key, value)`
- `arr.pull(key, value)`
- `arr.spitOut(key)`
- `arr.Erazer()`
- `arr.leg()`
- `arr.dupeMe()`
- `arr.smoosh(otherArray)`
- `arr.wiggleWobble(x, y)`

Behavior notes:

- Sparse numeric keys are supported.
- Missing index read returns `NULL` with plain indexing.
- `GatherStuff` errors when key is missing.

## BUBBLE (`ASS[BUBBLE]`)

Methods:

- `bub.push(v1, v2, ...)`
- `bub.GatherStuff(i)`
- `bub.pull(i, replacement)`
- `bub.spitOut(i)`
- `bub.pop()`
- `bub.popThat(value)`
- `bub.count()`
- `bub.countThat(value)`
- `bub.leg()`
- `bub.dupeMe()`
- `bub.smoosh(otherBubbleOrArray)`
- `bub.Erazer()`

Behavior notes:

- Bubble locks element type on first inserted item.
- Later inserts/coercions must match that locked type.

## Structs

Definition:

```txt
struct Demo {
    pub varav NUMNUM x $ 1
    notPub varav LOTSOFCHARS secret $ "shh"

    pub fortnight NULL pub let night ping {
        soutn(x)
    }
}
```

Usage:

```txt
varav Demo d $ ASS[Demo]
soutn(d.x)
d.ping()
```

Notes:

- Struct constructors currently do not take arguments.
- Struct methods currently do not take arguments.

## Special Runtime Values And Methods

## Source Input

`SOURCE["KEY"]` creates a source key token for input helpers.

Methods:

- `SOURCE["KEY"].await?("Yes")` reads a line immediately.
- `SOURCE["KEY"].await?("No")` returns pending token.
- `pending.TimeOut(seconds)` waits with timeout.

`await?` can also be called on a plain string target.

## String Methods

- `.leg()`
- `.replacio(old, new)`
- `.splitzo(delim)`
- `.trimtrim()`
- `.revvv()`
- `.parmesan(typeName)`
- `.ToCharARARARARR()`
- `.WEGOINGUP()`
- `.WEGOINGDOWN()`
- `.boopIt(suffix)`
- `.simelar(other, thresholdPercent)`
- `.simelaritys()` chain starter

`simelaritys` chain pattern:

```txt
val.simelaritys().A(cond1).B(cond2).ok()
```

Every chain step except `ok()` takes exactly one BOOL.

## Merge Conflict Helper

```txt
mergeConflict(leftStr, rightStr).merge("mode")
```

Modes:

- `left`
- `right`
- `both`
- `shifted`
- `upper`
- `lower`
- `blank`
- `xmerge`
- `hash`

## PATH Methods

- `.wDir()` (resolve relative to current working dir)
- `.hDir()` (resolve relative to user home)
- `.ensure()` (error if path missing)
- `.ensureItExists()` (create path/parents)

## Connection Methods

After `varav Connection c $ ASS[Connection]("func")`:

- `c.start()`
- `c.awayit()`
- `c.wait(seconds)`
- `c.kill()`

## Modules

Import syntax:

```txt
GimmeThat calculator
GimmeThat OIOIOI
GimmeThat NetStuff
```

Scope behavior:

- If imported inside `MASTER`, module availability is global.
- Otherwise import is local to that function call.

Module names and method names are matched case-insensitively.

## `calculator` Module

Methods (2 args each):

- `Add(a, b)`
- `Sub(a, b)`
- `Mul(a, b)`
- `Div(a, b)`
- `Power(a, b)`
- `Mod(a, b)`

Notes:

- `Div` with two integers uses integer division in the module.
- `Mod` by zero raises runtime error.

## `OIOIOI` Module

- `BookWorm(path, delimiter)` -> ARRAY of strings
- `BookWriter(path, text)` -> overwrite file
- `BookWriter(path, text, lineIndex)` -> write specific line (auto-extends)

Delimiter escape strings supported in `BookWorm`:

- `"\\n"`, `"\\r\\n"`, `"\\r"`, `"\\t"`

## `NetStuff` Module

- `Ping(host, port?)` -> BOOL
- `Resolve(host)` -> ARRAY of IP strings

## Script Header And Registry System

Each script intended for multi-file mode starts with:

```txt
SOURCE.SCRIPT.EXECUTION("YES|NO")[order]
```

## Register Declaration

Inside a non-running (`NO`) script:

```txt
SOURCE.REGISTER.REG("myReg") {
    helperA
    helperB
}
```

## Register Load

In executable code or top-level:

```txt
SOURCE.REGISTER.LOAD("myReg")
```

After load, registered functions become callable.

## Known Limitations

- No function parameters yet (regular or struct methods).
- No official comment syntax in parser/lexer.
- No logical operators like `&&` / `||` / unary `!` boolean-not.
- This is a meme language toy, not a production-safe runtime.

## Example Files In This Repo

- `owo/main.owo`: speed-typing mini-game style flow.
- `owo/test.owo`: broad language feature examples.
- `owo/testB.owo`: registry + additional module/collection demos.
- `owo/idk.owo`: small helper register sample.

## Starter Demo Templates (Folder Style)

These are small starter projects you can clone and tweak:

- `demo_projects/hello_print/main.owo`
- `demo_projects/counter_print/main.owo`
- `demo_projects/filelog_print/main.owo`
- `demo_projects/quiz_print/main.owo`
- `demo_projects/tasks_print/main.owo`

If you want the naming style you asked for, remove `_print` and run.

Example:

```bash
mv demo_projects/hello_print demo_projects/hello
cargo run -- demo_projects/hello/main.owo
```

Or keep `_print` and run directly:

```bash
cargo run -- demo_projects/hello_print/main.owo
```

## One More Time: Purpose

This language exists for fun. It is a meme language I made some time ago, and this repository is the interpreter playground for it.
