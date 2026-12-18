use ara1659::{analyze, demo_json, grafico_svg, health_json, parse_input, verdict, DEMO, PAGE};

#[test]
fn demo_known_values() {
    let (m, score) = analyze(DEMO[0], DEMO[1], DEMO[2]);
    let want = [7.5000, 5.0000, 0.5000];
    for i in 0..3 {
        assert!((m[i] - want[i]).abs() < 0.01, "metric {} = {}", i, m[i]);
    }
    assert!((score - 98.0000).abs() < 0.01, "score = {}", score);
}

#[test]
fn verdict_bands() {
    assert_eq!(verdict(90.0), "high");
    assert_eq!(verdict(50.0), "mid");
    assert_eq!(verdict(10.0), "low");
}

#[test]
fn invalid_inputs_are_sanitised() {
    let (m, score) = analyze(f64::NAN, 0.0, f64::INFINITY);
    assert!(m.iter().all(|v| v.is_finite()));
    assert!(score.is_finite());
}

#[test]
fn chart_is_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

#[test]
fn health_and_demo_json() {
    assert!(health_json().contains("\"agente\":\"ara1659\""));
    assert!(demo_json().contains("\"score\""));
}

#[test]
fn parse_example_input() {
    let text = std::fs::read_to_string("exemplo/input.json").unwrap();
    let v = parse_input(&text).expect("parse exemplo");
    assert_eq!(v, DEMO);
}

#[test]
fn page_is_trilingual() {
    for s in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(s), "page missing {}", s);
    }
    for key in ["title", "run", "disclaimer", "privacy", "m0", "in2"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(PAGE.matches(&pat).count(), 3, "key {}", key);
    }
}

#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
