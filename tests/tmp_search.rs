//! Temporary search (mutant applied by hand).
use ricemath_extreme::gev_fit_mle;

#[test]
fn tmp_search() {
    let base = [
        0.0_f32,
        1.9522877e-12,
        4.969293e-6,
        0.00016311133,
        13.814903,
        30.789091,
        36.892372,
        103.49078,
    ];
    let mut found = 0;
    for e in 340..420 {
        for m in 0..10 {
            let unit = (10.0_f64.powf(-f64::from(e) / 10.0 - f64::from(m) / 100.0)) as f32;
            let t = base.map(|x| x * unit);
            match gev_fit_mle(&t) {
                Ok(p) if p.scale == 0.0 && found < 8 => {
                    found += 1;
                    println!("ZERO unit={unit:e} {p:?} {t:?}");
                }
                r if m == 0 => println!("{unit:e} {r:?}"),
                _ => {}
            }
        }
    }
}
