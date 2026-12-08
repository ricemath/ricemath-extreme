//! Temporary search (mutant applied by hand).
use ricemath_extreme::{gev_fit_mle, gev_fit_pwm};

#[test]
fn tmp_search() {
    let mut seed = 99u64;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let (mut low, start) = (1.0_f32, std::time::Instant::now());
    while start.elapsed().as_secs() < 80 {
        let n = 3 + (rnd() % 8) as usize;
        let ties = 1 + (rnd() as usize % (n - 1));
        let power = 1 + (rnd() % 12) as i32;
        let jitter = [0.0_f32, 1e-6, 1e-4, 1e-2][(rnd() % 4) as usize];
        let mut d = [0.0_f32; 10];
        for (i, x) in d[..n].iter_mut().enumerate() {
            let v = (rnd() % 1_000_000) as f32 / 1e6;
            *x = if i < ties {
                v * jitter
            } else {
                v.powi(power) * 1000.0
            };
        }
        d[..n].sort_by(f32::total_cmp);
        let data = &d[..n];
        if let (Ok(p), Ok(w)) = (gev_fit_mle(data), gev_fit_pwm(data)) {
            let rel = p.scale / w.scale;
            if p.shape > -1.0 && rel < low {
                low = rel;
                println!("rel={rel:e} {p:?} data={data:?}");
            }
        }
        // The same data in units near the bottom of the type.
        let unit = 10.0_f32.powi(-((rnd() % 8) as i32) - 34);
        let mut t = d;
        t.iter_mut().for_each(|x| *x *= unit);
        if let Ok(p) = gev_fit_mle(&t[..n]) {
            assert!(p.scale > 0.0, "ZERO {p:?} data={:?}", &t[..n]);
        }
    }
}
