//! The bridge in a store-only host: the vendored xetal-play (what the
//! browser runs) with hello linked statically, its facade served from
//! the store, gives the same output as xetal-x does on the command line.

use std::sync::Arc;

use xetal_ext_bridge::ExtStore;
use xetal_ext_loader::Registry;
use xetal_store::Memory;

const FACADE: &str = include_str!("../../../extensions/hello/lib/Hello.xtl");
// the binding macro the facade is written with
const FFI: &str = include_str!("../../../lib/Ffi.xtlm");
const TOUR: &str = include_str!("../../../extensions/hello/demos/tour.xtl");
const TOUR_OUT: &str = include_str!("../../../extensions/hello/tests/hello-demo-tour.out");

fn install() {
    let mut registry = Registry::new();
    registry
        .load_static(xetal_ext_hello::__xetal_extension::descriptor)
        .unwrap();
    let store = ExtStore::new(Memory::default(), registry)
        .with_facade("Hello.xtl", FACADE)
        .with_facade("Ffi.xtlm", FFI);
    xetal_store::install(Arc::new(store));
}

#[test]
fn hello_tour_runs_as_on_the_command_line() {
    install();
    let run = xetal_play::run(TOUR, 1);
    assert_eq!(run.err, "");
    assert_eq!(run.out, TOUR_OUT);

    // a native failure is the program's error, as on the command line
    let run = xetal_play::run("\"hx:\" u_se< \"Hello\"\nhx:f_ail @\n", 1);
    assert!(
        run.err.contains("ext:hello/fail: hello was asked to fail"),
        "{}",
        run.err
    );

    // an error code the function chose: it leads the message on the
    // channel, ?error and ?message give it, and a facade bound with
    // ffi:c_oded< raises the error under it
    let run = xetal_play::run("[]N_GET \"ext:hello/refuse\"\n", 1);
    assert!(
        run.err
            .contains("error[io]: []N_GET: ext:hello/refuse: refused: hello was asked to refuse"),
        "{}",
        run.err
    );
    let asked = "'{ @ -> []N_GET \"ext:hello/refuse\" } []T_RAP '{ e -> []R_ECOVER []N_GET \"ext:hello/refuse?error\" }\n[]N_GET \"ext:hello/refuse?message\"\n";
    let run = xetal_play::run(asked, 1);
    assert_eq!(run.err, "");
    assert_eq!(run.out, "refused\nhello was asked to refuse\n");
    // one that chose none, and one not called yet, have none
    let none = "'{ @ -> []N_GET \"ext:hello/fail\" } []T_RAP '{ e -> []R_ECOVER []N_GET \"ext:hello/fail?error\" }\nt_ally []N_GET \"ext:hello/answer?error\"\n";
    let run = xetal_play::run(none, 1);
    assert_eq!(run.err, "");
    assert_eq!(run.out, "\n0\n");
    let run = xetal_play::run("\"hx:\" u_se< \"Hello\"\nhx:r_efuse @\n", 1);
    assert!(
        run.err
            .contains("error[refused]: hello/refuse: hello was asked to refuse"),
        "{}",
        run.err
    );

    // bytes cross as they are, both ways, with their shape
    let bytes = "b := 2 3 r_eshape b_yte 0 1 127 128 200 255\nn := b []B_PUT \"ext:hello/echo?bytes=\" c_at f_ormat s_hape b\nv := []B_GET \"ext:hello/echo?bytes\"\n[]N_GET \"ext:hello/echo?kind\"\nb m_atch (f_loor n_umbers []N_GET \"ext:hello/echo?shape\") r_eshape v\n";
    let run = xetal_play::run(bytes, 1);
    assert_eq!(run.err, "");
    assert_eq!(run.out, "bytes\n1\n");
    let run = xetal_play::run(
        "\"hx:\" u_se< \"Hello\"\nb := 2 2 r_eshape b_yte 9 8 7 255\nb m_atch hx:b_ytes b\n",
        1,
    );
    assert_eq!(run.err, "");
    assert_eq!(run.out, "1\n");
    // a reply that is not bytes is refused by name
    let run = xetal_play::run("[]B_GET \"ext:hello/answer?bytes\"\n", 1);
    assert!(
        run.err
            .contains("ext:hello/answer?bytes: the reply is int, not bytes"),
        "{}",
        run.err
    );

    // other files still reach the wrapped store
    let run = xetal_play::run("n := \"x\" []N_PUT \"note.txt\"\n[]N_GET \"note.txt\"\n", 1);
    assert_eq!(run.out, "x\n");
}
