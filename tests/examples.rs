// The rules of the layout on the diagrams in examples/, and that a broken source is an error and never a crash.
mod help;
use help::*;
use micro_mermaid::draw;

fn sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let files = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "mmd"));
    let all: Vec<_> = files.map(|f| (f.display().to_string(), std::fs::read_to_string(&f).unwrap())).collect();
    assert_eq!(all.len(), 3);
    all
}

#[test]
fn the_examples_are_drawn_whole() {
    for (name, source) in sources() {
        let d = place(&source);
        no_faults(&d, &source);
        assert!(d.left_out.is_empty(), "{name}: {:?}", d.left_out);
    }
}

#[test]
fn a_broken_source_is_an_error_and_not_a_crash() {
    let odd = ["", "%%{", "---", "subgraph a", "a[(", "a --> ", "end", "\u{301}\u{10ffff}", "\"", "note right of a", ":::", "|", "#a\u{a0};"];
    for (_, source) in sources() {
        let all: Vec<char> = source.chars().collect();
        // Every fifth place: all of them take minutes and found nothing more.
        for cut in (0..all.len()).step_by(5) {
            let (a, b) = all.split_at(cut);
            for odd in odd {
                // With the odd piece put in, with it and nothing after it, and in place of 7 letters.
                for rest in [b, &[], &b[b.len().min(7)..]] {
                    let text: String = a.iter().copied().chain(odd.chars()).chain(rest.iter().copied()).collect();
                    let _ = draw(&text, 400.0, &|t, _| (t.len() as f64, 17.0));
                }
            }
        }
        draw(&source, 1.0, &|_, _| (0.0, 0.0)).unwrap();
    }
}
