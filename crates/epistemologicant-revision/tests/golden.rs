//! Determinism evidence: revision reasons over fixed bases must match `golden/revision.txt` byte for byte.
//! Regenerate after an intended change: `BLESS=1 cargo test -p epistemologicant-revision --test golden`.
use epistemologicant_revision::*;

fn p(s: &str) -> Prop {
    Prop::atom(s)
}

fn show(out: &mut String, title: &str, v: &Verdict<Base<&'static str, Prop>>) {
    *out += &format!("== {title}\nkept ids: {:?}\n", v.value.ids());
    for r in &v.reasons {
        *out += &format!("{} | {}\n", r.rule, r.note);
    }
}

fn render() -> String {
    let l = PropLogic;
    let mut b = Base::new();
    b.insert("rain", p("rain"), 3).unwrap();
    b.insert("rule", p("rain").imp(p("wet")), 1).unwrap();
    b.insert("sun", p("sun"), 2).unwrap();
    let mut out = String::new();
    show(
        &mut out,
        "contract wet",
        &contract(&l, &b, &p("wet")).unwrap(),
    );
    show(
        &mut out,
        "contract dry-unrelated",
        &contract(&l, &b, &p("snow")).unwrap(),
    );
    show(
        &mut out,
        "revise not-wet",
        &revise(&l, &b, "dry", p("wet").not(), 5).unwrap(),
    );
    let mut t = Base::new();
    t.insert("x", p("rain"), 2).unwrap();
    t.insert("y", p("rain").imp(p("wet")), 2).unwrap();
    show(&mut out, "tie", &contract(&l, &t, &p("wet")).unwrap());
    out
}

#[test]
fn output_is_identical_to_golden() {
    let got = render();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/golden");
    let path = format!("{dir}/revision.txt");
    if std::env::var_os("BLESS").is_some() {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(&path, &got).unwrap();
    }
    let want = std::fs::read_to_string(&path).expect("golden file missing; run with BLESS=1 once");
    assert_eq!(got.replace("\r\n", "\n"), want.replace("\r\n", "\n"));
}
