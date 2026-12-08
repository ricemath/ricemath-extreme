//! Temporary search.
use ricemath_extreme::gev_fit_mle;

#[test]
fn tmp_search() {
    let mut seed = 12345u64;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let (mut ok, mut low) = (0, f32::MAX);
    for _ in 0..600_000 {
        let n = 3 + (rnd() % 8) as usize;
        let kind = rnd() % 3;
        let unit = [1.0_f32, 1e-36, 1e-37, 4e-38][(rnd() % 4) as usize];
        let mut d = [0.0_f32; 10];
        for x in d[..n].iter_mut() {
            let v = (rnd() % 1_000_000) as f32 / 1e6;
            *x = unit
                * match kind {
                    0 => (rnd() % 4) as f32,
                    1 => v * v * v * v * v * v * 1000.0,
                    _ => {
                        if rnd() % 3 == 0 {
                            v * 100.0
                        } else {
                            v * 1e-3
                        }
                    }
                };
        }
        d[..n].sort_by(f32::total_cmp);
        if let Ok(p) = gev_fit_mle(&d[..n]) {
            ok += 1;
            let rel = p.scale / (d[n - 1] - d[0]);
            if rel < low {
                low = rel;
                println!("rel={rel:e} {p:?} data={:?}", &d[..n]);
            }
            assert!(p.scale > 0.0, "ZERO {p:?} data={:?}", &d[..n]);
        }
    }
    println!("ok={ok} low={low:e}");
}
