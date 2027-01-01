# process

Run other programs from X_eTaL: an executable and a list of argument
texts (never a shell's command line), a working directory, changes to
the environment, standard input as text or bytes, a timeout. Back come
how the run ended, its exit status or signal, both output streams as
text or bytes, and the elapsed time. Several programs run at once. Also
here: reading an environment variable, finding a program on `PATH`,
and temporary directories. Unix only (macOS and Linux).

- Package: `extensions/process/` (`extension.toml`; library
  `xetal_ext_process`: `libxetal_ext_process.dylib` on macOS, `.so` on
  Linux)
- Facade: `lib/Process.xtl`, recommended alias `pr:`; its plumbing is
  `lib/ProcessNative.xtl` (`pn:`), the native functions one line each
- Native crates: `nix` (signals to a process group)

The engine (`rust/src/engine/`) and the shape of the functions are
X_eTaL-VizForge's `vizforge-proc`, `vizforge-host-proc` and
`vizforge-host-sys` (same author, MIT), offered by its ask VE1; here
standard input and both outputs also cross as bytes, and every failure
has an error code of its own.

## From X_eTaL

```
"pr:" u_se< "Process"
(why, status, out, err, seconds) := pr:r_un pr:c_ommand ("ffprobe", "-v" "error" "clip.mp4")
```

A program to run is a spec, made by `pr:c_ommand (program, args)` and
filled from right to left by the setters, each of which gives the spec
back:

```
pr:r_un 2.5 pr:t_imeout "/tmp" pr:i_n pr:c_ommand ("ls", "-l" "-a")
```

The arguments are a list of texts, each handed to the program as it
is: there is no shell, so nothing is split, expanded or quoted. No
arguments is an empty list, `0 t_ake e_nclose ""`; one argument is
`e_nclose "-v"`.

| Export | What |
| ------ | ---- |
| `pr:c_ommand (program, args)` | a spec: a program (a path, or a name found on `PATH`) and its arguments |
| `dir pr:i_n spec` | the program runs in this directory |
| `(name, value) pr:s_et spec` | the program sees this environment variable; the rest it inherits |
| `name pr:u_nset spec` | the program does not see this variable |
| `text pr:i_nput spec` | text for its standard input (empty without one) |
| `bytes pr:i_nputBytes spec` | Bytes for its standard input, as they are |
| `seconds pr:t_imeout spec` | the program, and what it started, is ended when it has run this long |
| `bytes pr:b_ound spec` | how much of each output stream is kept (16 MiB unless set) |
| `pr:r_un spec` | starts it and waits: `(why, status, out, err, seconds)`, `out` and `err` text |
| `pr:r_unBytes spec` | the same, `out` and `err` Byte vectors, exactly what was written |
| `pr:o_utput spec` | its standard output; `error[failed]` unless it exited with status 0 |
| `pr:s_tart spec` | starts it and gives the run at once |
| `pr:d_one? run` | 1 when the run has finished; never waits |
| `pr:a_ny runs` | waits until one of the runs has finished and gives it |
| `pr:s_top run` | asks the run to end, with what it started: SIGTERM, then SIGKILL half a second later |
| `pr:w_ait run`, `pr:w_aitBytes run` | waits for a started run: the five results, as `pr:r_un` and `pr:r_unBytes` give them |
| `pr:e_nv? name` | 1 when the environment variable is set |
| `pr:e_nv name` | its value; `error[no-env]` when it is not set |
| `default pr:e_nvOr name` | its value, or the default |
| `pr:f_ind name` | the path of a program found on `PATH`; empty when there is none |
| `pr:t_emp prefix` | makes a new directory under the system's temporary directory, readable by its owner only; its path |
| `pr:c_lear path` | removes a directory `pr:t_emp` made in this run, with what is in it |
| `pr:l_ive @` | how many started programs have not ended and been collected |
| `pr:k_ept @` | specs, runs, finished runs kept, and programs alive: `0 0 0 0` when nothing is left |

`why` is `exit`, `signal`, `timeout` or `stopped`; `status` is the exit
status, or the signal's number negated (a program killed by signal 9
has status -9). A program that ran and failed is a result, not an
error: look at `why` and `status`.

Both output streams are read while the program runs, so neither can
fill and stall it. Each is kept up to the bound; a program may write
more, the rest is read and dropped, and waiting for the run is then
`error[cut]` rather than a part of the output.

A program runs in a process group of its own: a timeout or a stop ends
it and what it started, and a finished run leaves nothing behind.

## Errors

Every failure is an X_eTaL error with a code of its own (the functions
are bound with `ffi:c_oded<`, docs/ffi-macro.md), so a program traps
the one it expects:

| Code | When |
| ---- | ---- |
| `no-program` | the program is not found, or may not be run |
| `no-directory` | the working directory is not a directory |
| `start` | the program could not be started for another reason |
| `cut` | a run wrote more than its bound keeps |
| `failed` | `pr:o_utput`: the run did not exit with status 0 |
| `no-handle` | not a spec, a run or a finished run (a spec is used up by its start, a run by its wait) |
| `no-runs` | `pr:a_ny` of no runs |
| `bad-program`, `bad-arguments`, `bad-lengths`, `bad-name`, `bad-timeout`, `bad-bound`, `bad-prefix` | an argument that cannot be used: an empty program name, a NUL in an argument, a variable's name with `=`, a timeout not above 0 |
| `no-env` | `pr:e_nv` of a variable that is not set |
| `not-text` | a variable's value is not UTF-8 |
| `not-temp` | `pr:c_lear` of a path `pr:t_emp` did not make in this run |
| `no-temp` | a temporary directory could not be made or removed |

```
'{ @ -> pr:o_utput pr:c_ommand ("ffmpeg", e_nclose "-version") } []T_RAP '{ e ->
  ([]E_CODE e) m_atch "no-program" ? []R_ECOVER ""
  []H_ALT e
}
```

## Native functions

ABI V1 has no handles and a function takes two arguments at most, so a
spec and a run are Ints the extension gives out, and a spec is filled
in several calls. `lib/ProcessNative.xtl` binds each.

| Native name | Arity | X_eTaL type | What |
| ----------- | ----- | ----------- | ---- |
| `spec` | 1 | `Char -> Int` | a spec for a program |
| `args` | 2 | `Int -> Char -> Int` | the arguments joined into one text |
| `lengths` | 2 | `Int -> Float -> Int` | each argument's length in characters, cutting the joined text |
| `dir`, `set`, `unset`, `input` | 2 | `Int -> Char -> Int` | the directory; `NAME=value`; a name; text for standard input |
| `input_bytes` | 2 | `Int -> Byte -> Int` | Bytes for standard input |
| `timeout`, `bound` | 2 | `Int -> Float -> Int` | seconds; bytes |
| `start` | 1 | `Int -> Int` | starts the spec's program; the run |
| `done`, `wait`, `stop`, `free` | 1 | `Int -> Int` | finished?; wait and give the status; ask it to end; forget a finished run |
| `any` | 1 | `Int -> Int` | waits for the first of several runs |
| `why`, `out`, `err` | 1 | `Int -> Char` | a finished run's ending, and its outputs as text |
| `out_bytes`, `err_bytes` | 1 | `Int -> Byte` | its outputs as bytes |
| `status`, `cut` | 1 | `Int -> Int` | its status; bytes written beyond the bound |
| `seconds` | 1 | `Int -> Float` | how long it ran |
| `kept` | 0 | `Unit -> Int` | specs, runs, finished runs kept, programs alive |
| `env`, `which`, `temp` | 1 | `Char -> Char` | a variable's value; a program's path; a new temporary directory |
| `has`, `clear` | 1 | `Char -> Int` | is the variable set; remove a temporary directory |

## Build and test

```sh
just build      # the native library and xetal-x
just test       # Rust tests (rust/tests) and reg-rs tests (tests/)
just list       # the functions as xetal-x sees them
```

The tests run `sh`, `cat`, `printf`, `sleep`, `sort`, `wc`, `echo`,
`true` and `test`, which every macOS and Linux has.

## Demos

`demos/tools.xtl` (`just demo tools`): arguments handed over as they
are, standard input, a failure as a result, three programs at once, a
timeout. It has no recording yet.
