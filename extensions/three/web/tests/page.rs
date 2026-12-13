//! The page's program, run as the page runs it (natively here, where
//! nothing is drawn): the city of two seeds, each the same number of
//! calls; its tables, given typed, are the numbers the text city writes.

use std::sync::Mutex;

use three_web::{Table, about, build, install, library, program, rendered};
use xetal_ext_shell::run::run;

/// What the page was given last.
static GIVEN: Mutex<Vec<Table>> = Mutex::new(Vec::new());

fn keep(tables: &[Table]) -> Result<(), String> {
    *GIVEN.lock().unwrap() = tables.to_vec();
    Ok(())
}

/// The calls of a program's run, which must succeed.
fn calls(src: &str) -> String {
    let o = run(src);
    assert_eq!(o.err, "");
    o.out
}

/// The numbers of `nums('...', k)` or a table's, as f64s.
fn numbers(text: &str) -> Vec<f64> {
    text.split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect()
}

/// The typed city is the text city: each line of its calls is the text
/// city's, but where it reads table(i, k) the text city has the same
/// numbers in nums('...', k).
fn same_city(seed: u32) {
    assert!(
        build(seed, keep)
            .unwrap()
            .starts_with(&format!("seed {seed}: 84 calls"))
    );
    let tables = GIVEN.lock().unwrap().clone();
    assert_eq!(tables.len(), 26);
    let head = "\"nc:\" u_se< \"NeonCity\"\n";
    let text = calls(&format!(
        "{head}({seed}, \"media\", 1280, 720, 30, 24, \"GPU\") nc:c_ity 0\n"
    ));
    let typed = calls(&format!(
        "{head}(\"media\", 1280, 720, 30, 24, \"GPU\") nc:c_ityTables 0\n"
    ));
    assert_eq!(text.lines().count(), typed.lines().count());
    let mut read = 0;
    for (t, y) in text.lines().zip(typed.lines()) {
        let Some(at) = y.find("table(") else {
            assert_eq!(t, y);
            continue;
        };
        let close = at + y[at..].find(')').unwrap();
        let (i, k) = y[at + 6..close].split_once(", ").unwrap();
        let (i, k): (usize, usize) = (i.parse().unwrap(), k.parse().unwrap());
        // the text city's numbers in that place
        let from = at + "nums('".len();
        let end = from + t[from..].find('\'').unwrap();
        assert_eq!(t[..at], y[..at], "{y}");
        assert_eq!(t[end..], format!("', {k}{}", &y[close..]), "{y}");
        let table = &tables[i - 1];
        assert_eq!(table.cols, k, "{y}");
        assert_eq!(numbers(&t[from..end]), table.data, "{y}");
        read += 1;
    }
    assert_eq!(read, 26, "every table is read once");
}

#[test]
fn a_seed_builds_a_city() {
    assert_eq!(install(), 3);
    // run as text, the tables are printed and the calls counted
    let o = run(&program(7));
    assert_eq!(o.err, "");
    assert!(o.out.trim().ends_with("84"), "{}", o.out);
    same_city(7);
    same_city(8);
    // drawn decorated: the underlined letter of a function, in spans
    let shown = rendered(7);
    assert!(shown.contains("<span class=\"t-"));
    assert!(!shown.contains("u_se"));
    // the About dialog's facts and sources
    let facts = about();
    assert!(facts.contains("MIT License") && facts.contains("class=\"stamp\""));
    assert!(!facts.contains("build") && !facts.contains("sha "));
    assert!(library("NeonCity").contains("<span class=\"t-"));
    assert_eq!(library("nothing"), "");
}
