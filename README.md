owo_lang Cheatsheet
===================

Core Types
- `NUMNUM` (int), `FLOWTING` (float), `SMOL` (byte), `LOTSOFCHARS` (string), `BOOL`, `NULL` (numeric 0 / void placeholder).
- `PATH` (file path helper) — build with `ASS[PATH]("/some/file.txt")`.

Variables
- Declare: `varav TYPE name $ expr` (alias `varvar`). Example: `varav NUMNUM score $ 10`.
- Local-only: add `lonely` after `varav/varvar` to keep the variable scoped to the current function: `varav lonely NUMNUM secret $ 99`.
- Arrays (sparse/infinite): declare with the “Alternative Super Setter” literal `ASS[ARARARY]`, element type is the declared type. Example:
  - `varav NUMNUM arr $ ASS[ARARARY]`
  - Assign/read: `arr[1] $ 45`, `soutn(arr[1])` (missing slots yield `NULL`).
- Expressions support numbers, strings, `true/false`, identifiers, arithmetic `+ - * /`, comparisons `> < >= <= == !=`, parentheses, `call funcName`, `mergeConflict(...)`, chained `.swollow(...)`, and array indexing `name[expr]`.
- Structs: define with `struct Name { pub varav TYPE field $ expr; notPub varav TYPE secret $ expr; pub fortnight ... }`. Instantiate with `ASS[Name]`, e.g. `varvar Name inst $ ASS[Name]`. `pub` fields/methods accessible from outside; `notPub` only from inside that struct’s methods.

Functions & Execution Model
- Define: `fortnight <ReturnType> <pub|notPub> let <day|midday|night|midnight> [MASTER] name { ... }`
- Exactly one `MASTER` required; it runs first. Then all `day` (non-master), then all `midday`. `night`/`midnight` run only when `call`ed.
- `midnight` functions swallow runtime errors and return `NULL` on error.
- `return expr` (or bare `return` => `NULL`); return value must match the declared type.
- Variables are global unless declared `lonely`, which restricts them to the current function invocation.

Control Flow
- If / else-if / else:
  ```
  IfThis cond ThenThat { ... }
  nevermind IfThis otherCond ThenThat { ... }  # else-if
  nevermind { ... }                            # else
  ```
- While-style loop: `loop <cond> daloop { ... }` (cond must be `BOOL`).
- For loop (Java-style 3-part): `forgor (init , condition , increment) daloop { ... }`
  - `init`/`increment` can be `varav/varvar` or any expression statement; omit by leaving empty before/after commas.
- For-each over arrays: `ForEvery varav TYPE name IN <array> daloop { ... }`
- Switch/match:
  ```
  Simelar expr {
    "case" -> { ... }
    42 -> { ... }
    lascht -> { ... }   # default
  }
  ```
- `iAmOut` = break, `NahNextOne` = continue (usable inside loops).
- Try/catch:
  ```
  fuckAround { ... }
  findOut IfThis cond ThenThat { ... }
  findOut { ... }      # at least one findOut required
  ```

I/O
- `soutn "text"` or `soutn(expr)` (alias `print` also works).

Methods on Strings / Arrays
- Common: `.leg()` returns length (string chars or array element count).
- Strings: `.WEGOINGUP()` uppercases, `.WEGOINGDOWN()` lowercases.
- Arrays:
  - `.GatherStuff(key)` fetches an element by key; errors if missing (swallowable).
  - `.push(key, value)` stores value at key (overwrites).
  - `.pull(key, value)` returns current value at key (or `NULL` if missing) then stores the new one.
  - `.Erazer()` clears the array.
- Bubble (bag/queue with implicit indexes): declare with `ASS[BUBBLE]`; element type is the declared type.
  - `.push(any, any)` appends values (enforces declared type if set).
  - `.GatherStuff(i)` fetches by position; `.pull(i, val)` replaces position; `.spitOut(i)` removes by position.
  - `.pop()` empties and returns how many were removed; `.popThat(val)` removes one matching value or errors.
  - `.count()` length; `.countThat(val)` occurrences of that value.
  - `.leg()` length; `.dupeMe()` clone; `.smoosh(otherBubbleOrArray)` appends contents.
- Similarity helpers:
  - `<value>.simelar(other, thresholdPercent)` -> BOOL. Strings compare per-position similarity; numbers compare relative closeness. Threshold 0–100.
  - `<value>.simelaritys().A(bool).B(bool).C(bool).ok()` chains BOOL checks (AND). `A/B/C/...` take one BOOL; `.ok()` ends the chain.
PATH helpers
- Build with `ASS[PATH]("relative/or/absolute")`.
- `.wDir()` resolves relative paths against the current working directory (keeps absolute paths unchanged).
- `.hDir()` resolves relative paths against the user’s home directory (keeps absolute paths unchanged).
- `.ensure()` errors if the path does not exist (can be swollowed).
- `.ensureItExists()` creates missing parents and then creates the file (if it looks like a file) or directory; returns the resolved PATH. All PATH helpers chain.
- Structs:
  - Property read: `inst.field` (only works for `pub` fields; `notPub` errors outside the struct).
  - Methods: call as `inst.method()`; respect `pub`/`notPub` visibility (notPub callable only inside that struct’s methods).
- Silly commandlets:
  - Strings: `.boopIt(str)` returns `UPPER(original) + "-" + str`.
  - Strings extra silly: `.replacio(old, new)` replace all; `.splitzo(delim)` split into ARRAY; `.trimtrim()` trims; `.revvv()` reverses.
  - Arrays: `.wiggleWobble(x, y)` returns a `NUMNUM` of `len + x - y` (parameters make little sense on purpose).
  - Arrays extra silly: `.spitOut(key)` removes and returns value (NULL if missing); `.dupeMe()` shallow clone; `.smoosh(otherArray)` appends elements of another ARRAY to the end.
- Concurrency-ish helpers:
  - Build a connection to a function: `varav Connection c $ ASS[Connection]("funcName")`.
  - `c.start()` runs the target function once and stores the result.
  - `c.awayit()` waits/runs and returns the result (if already finished, reuses it).
  - `c.kill()` marks the connection as killed (further start/awayit error).

Error Swallowing
- `<expr>.swollow(fallback)`; chains allowed, e.g. `(1/0).swollow(4/0).swollow(40+3)`.

Merge Conflict Expression
- `mergeConflict(strA, strB).merge("mode")` — if strings differ (length or any char), `mode` is required and must be non-empty `LOTSOFCHARS`.
- Modes: `left`, `right`, `both`, `shifted` (concat A+B), `upper`, `lower`, `blank` (drop mismatch), `xmerge` (insert `X`), `hash` (insert `#`).
- If no conflict, returns the left string unchanged.

Imports / Modules
- Load with `GimmeThat <module>` inside `MASTER` to make it global; inside other functions it is local to that function only.
- Available modules:
  - `calculator`
  - Access as `calculator.Add(1, 2)`, `calculator.Sub(...)`, `calculator.Mul(...)`, `calculator.Div(...)`, `calculator.Power(...)`, `calculator.Mod(...)`
  - Fails if you call without importing (`GimmeThat calculator`).
  - `OIOIOI` (I/O helpers)
    - `OIOIOI.BookWorm(path, delimiter)` -> returns ARRAY of LOTSOFCHARS, splitting file contents by delimiter. `path` can be `PATH` or LOTSOFCHARS.
    - `OIOIOI.BookWriter(path, text, line?)` -> writes LOTSOFCHARS to file at `path` (PATH or LOTSOFCHARS). If `line` is omitted, overwrites whole file. If `line` (0-based NUMNUM) is provided, replaces/extends that line and writes the file back. Returns `NULL`.
    - `BookWorm` understands `"\n"`, `"\r\n"`, `"\r"`, `"\t"` escape sequences in the delimiter.
  - `NetStuff` (basic networking)
    - `NetStuff.Ping(host, port?)` -> BOOL. Attempts TCP connect (default port 80).
    - `NetStuff.Resolve(host)` -> ARRAY of LOTSOFCHARS with IP addresses.

Booleans & NULL Coercion
- `NULL` coerces to 0 for numeric targets (`NUMNUM`/`FLOWTING`/`SMOL`), stays `NULL` for `NULL` type, and is not allowed for `LOTSOFCHARS`/`BOOL`.

Sample Script
- See `owo/test.owo` for a full walkthrough of functions, loops, arrays, mergeConflict, swollow, forgor, lonely variables, structs, and imports.

Multi-script loading
- Each `.owo` file can opt into execution by starting with: `SOURCE.SCRIPT.EXECUTION("YES")[n]`
  - `"NO"` skips execution.
  - `[n]` controls order (lower runs first).
  - Only one MASTER total across all loaded scripts.
- Scripts marked `"NO"` are parsed and their functions are stored under the register name matching the filename (e.g., `testB`).
- Load a register inside a running script with: `SOURCE.REGISTER.LOAD("registerName")`
