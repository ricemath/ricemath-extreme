//! Replay of the examples on the MATLAB and Octave page through the Rust code that the gateway calls.
//!
//! Each example on `docs/matlab.md` is a `matlab` block with the call, a marker line and a `text`
//! block with the printed result. This test reads each block, makes the same call in Rust and
//! compares the printed text. A text block that holds only an `@@name` line is not filled yet: the test
//! prints the replay text instead of comparing it.

use ricemath_extreme as rm;

const PAGE: &str = include_str!("../docs/matlab.md");
const MARK: &str = "<!-- expected output of the example above -->";

/// Format a number like the `%.12g` of C.
fn g12(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let sci = format!("{v:.11e}");
    let (mant, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    if (-4..12).contains(&exp) {
        let text = format!("{:.*}", usize::try_from(11 - exp).unwrap_or(0), v);
        if text.contains('.') {
            return text.trim_end_matches('0').trim_end_matches('.').to_string();
        }
        return text;
    }
    let mant = if mant.contains('.') {
        mant.trim_end_matches('0').trim_end_matches('.')
    } else {
        mant
    };
    format!("{mant}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().unwrap_or_else(|_| panic!("number {t}")))
        .collect()
}

/// Convert a whole-number argument of the page to a count.
fn uz(x: f64) -> usize {
    x.to_string().parse().expect("a whole number")
}

/// Format values one for each line.
fn lines(v: &[f64]) -> String {
    v.iter().fold(String::new(), |acc, x| acc + &g12(*x) + "\n")
}

/// Replay the tail estimators and the extremal index calls.
fn tail(name: &str, args: &[Vec<f64>]) -> Option<String> {
    let s = |i: usize| args[i][0];
    let d = |i: usize| args[i].as_slice();
    let one = |r: Result<f64, rm::Error>| format!("{}\n", g12(r.expect("call ok")));
    Some(match name {
        "hill_estimator" => one(rm::threshold::hill_estimator(d(0), uz(s(1)))),
        "moment_estimator" => one(rm::threshold::moment_estimator(d(0), uz(s(1)))),
        "pickands_estimator" => one(rm::threshold::pickands_estimator(d(0), uz(s(1)))),
        "runs_extremal_index" => one(rm::threshold::runs_extremal_index(d(0), s(1), uz(s(2)))),
        "intervals_extremal_index" => one(rm::threshold::intervals_extremal_index(d(0), s(1))),
        "runs_cluster_count" => {
            format!(
                "{}\n",
                rm::threshold::runs_cluster_count(d(0), s(1), uz(s(2))).expect("call ok")
            )
        }
        _ => return None,
    })
}

/// Parse one example into the function name and its arguments.
fn parse(code: &str) -> (String, Vec<Vec<f64>>) {
    let mut vars: Vec<(String, Vec<f64>)> = Vec::new();
    let mut call = None;
    for line in code.lines().map(str::trim_start) {
        if let Some((name, rest)) = line.split_once(" = [") {
            vars.push((
                name.trim().to_string(),
                numbers(rest.trim_end_matches("];")),
            ));
        } else if let Some(rest) = line.strip_prefix("result = ricemath.extreme.") {
            call = rest
                .strip_suffix(");")
                .and_then(|r| r.split_once('('))
                .map(|(n, a)| (n.to_string(), a.to_string()));
        }
    }
    let (name, args) = call.expect("a call line");
    let args: Vec<Vec<f64>> = args
        .split(", ")
        .map(|a| {
            vars.iter()
                .find(|(n, _)| n == a)
                .map_or_else(|| vec![a.parse().expect("a number")], |(_, v)| v.clone())
        })
        .collect();
    (name, args)
}

/// Run one call of the page and return the printed lines.
fn run(code: &str) -> String {
    let (name, args) = parse(code);
    let s = |i: usize| args[i][0];
    let d = |i: usize| args[i].as_slice();
    let one = |r: Result<f64, rm::Error>| format!("{}\n", g12(r.expect("call ok")));
    let params = |r: Result<rm::Params<f64>, rm::Error>| {
        let p = r.expect("call ok");
        format!(
            "loc: {}\nscale: {}\nshape: {}\n",
            g12(p.loc),
            g12(p.scale),
            g12(p.shape)
        )
    };
    let lmom = |r: Result<rm::LMoments<f64>, rm::Error>| {
        let m = r.expect("call ok");
        format!(
            "l1: {}\nl2: {}\nl3: {}\nt3: {}\n",
            g12(m.l1),
            g12(m.l2),
            g12(m.l3),
            g12(m.t3)
        )
    };
    if let Some(done) = tail(&name, &args) {
        return done;
    }
    match name.as_str() {
        "gev_pdf" => one(rm::gev_pdf(s(0), s(1), s(2), s(3))),
        "gev_ln_pdf" => one(rm::gev_ln_pdf(s(0), s(1), s(2), s(3))),
        "gev_cdf" => one(rm::gev_cdf(s(0), s(1), s(2), s(3))),
        "gev_sf" => one(rm::gev_sf(s(0), s(1), s(2), s(3))),
        "gev_quantile" => one(rm::gev_quantile(s(0), s(1), s(2), s(3))),
        "gpd_pdf" => one(rm::gpd_pdf(s(0), s(1), s(2), s(3))),
        "gpd_ln_pdf" => one(rm::gpd_ln_pdf(s(0), s(1), s(2), s(3))),
        "gpd_cdf" => one(rm::gpd_cdf(s(0), s(1), s(2), s(3))),
        "gpd_sf" => one(rm::gpd_sf(s(0), s(1), s(2), s(3))),
        "gpd_quantile" => one(rm::gpd_quantile(s(0), s(1), s(2), s(3))),
        "gev_mean" => one(rm::gev_mean(s(0), s(1), s(2))),
        "gev_variance" => one(rm::gev_variance(s(0), s(1), s(2))),
        "gpd_mean" => one(rm::gpd_mean(s(0), s(1), s(2))),
        "gpd_variance" => one(rm::gpd_variance(s(0), s(1), s(2))),
        "gev_l_kurtosis" => one(rm::lmoments::gev_l_kurtosis(s(0))),
        "gpd_l_kurtosis" => one(rm::lmoments::gpd_l_kurtosis(s(0))),
        "gev_l_moments" => lmom(rm::gev_l_moments(s(0), s(1), s(2))),
        "gpd_l_moments" => lmom(rm::gpd_l_moments(s(0), s(1), s(2))),
        "sample_l_moments" => lmom(rm::sample_l_moments(d(0))),
        "gev_fit_pwm" => params(rm::gev_fit_pwm(d(0))),
        "gev_fit_mle" => params(rm::gev_fit_mle(d(0))),
        "gpd_fit_pwm" => params(rm::gpd_fit_pwm(d(0), s(1))),
        "gpd_fit_mle" => params(rm::gpd_fit_mle(d(0), s(1))),
        "gev_log_likelihood" => one(rm::gev_log_likelihood(d(0), s(1), s(2), s(3))),
        "gpd_log_likelihood" => one(rm::gpd_log_likelihood(d(0), s(1), s(2), s(3))),
        "gev_score" => {
            let r = rm::likelihood::gev_score(d(0), s(1), s(2), s(3)).expect("call ok");
            lines(&r)
        }
        "gpd_score" => {
            let r = rm::likelihood::gpd_score(d(0), s(1), s(2), s(3)).expect("call ok");
            lines(&r)
        }
        "gev_return_level" => one(rm::gev_return_level(s(0), s(1), s(2), s(3))),
        "gev_return_period" => one(rm::return_level::gev_return_period(s(0), s(1), s(2), s(3))),
        "gpd_return_level" => one(rm::gpd_return_level(s(0), s(1), s(2), s(3), s(4))),
        "gpd_return_period" => one(rm::return_level::gpd_return_period(
            s(0),
            s(1),
            s(2),
            s(3),
            s(4),
        )),
        "mean_excess" => one(rm::mean_excess(d(0), s(1))),
        "gpd_mean_excess" => one(rm::gpd_mean_excess(s(0), s(1), s(2), s(3))),
        other => panic!("no replay for {other}"),
    }
}

/// Return each pair of a `matlab` block (with a replay call) and the `text` block after it.
fn pairs() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in PAGE.split(MARK).collect::<Vec<_>>().windows(2) {
        let code = part[0].rsplit("```matlab\n").next().unwrap_or("");
        let code = code.split("```").next().unwrap_or("");
        let text = part[1]
            .trim_start()
            .strip_prefix("```text\n")
            .and_then(|t| t.split("```").next());
        let text: Vec<&str> = text.unwrap_or("").lines().map(str::trim_start).collect();
        let text = format!("{}\n", text.join("\n"));
        out.push((code.to_string(), text));
    }
    out
}

#[test]
fn page_examples_match_the_rust_replay() {
    // Given each example block of docs/matlab.md, when the same call runs in Rust, then the printed text is equal.
    let found = pairs();
    assert!(!PAGE.contains("\n  @@"), "an example has no printed result");
    let print = false;
    assert!(
        found.len() >= 30,
        "the page must hold an example for each replayable function"
    );
    for (code, text) in found {
        let got = run(&code);
        if print {
            println!("=====\n{got}");
        } else {
            assert_eq!(got.trim_end(), text.trim_end(), "example differs: {code}");
        }
    }
}

#[test]
fn g12_prints_like_c() {
    // Given sample numbers, when formatted, then they match the %.12g rules of C.
    assert_eq!(g12(0.99), "0.99");
    assert_eq!(g12(3.0), "3");
    assert_eq!(g12(1.0e-7), "1e-07");
    assert_eq!(g12(1.5e15), "1.5e+15");
}
