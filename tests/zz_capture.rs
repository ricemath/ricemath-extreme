//! Capture.

fn readme_example_1() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::{gev_return_level, gev_sf};
    // Block maxima, in the same unit as loc and scale.
    let period = 100.0_f64;
    let loc = 10.0;
    let scale = 2.0;
    let shape = 0.1;
    let level = gev_return_level(period, loc, scale, shape)?;
    let exceedance = gev_sf(level, loc, scale, shape)?;
    assert!((exceedance * period - 1.0).abs() < 1e-12);
    assert!(level > loc);
    println!("100-block return level: {level:.4}");
    println!("exceedance probability: {exceedance:.4}");
    Ok(out)
}

fn readme_example_2() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::{Error, gev_return_level};
    // A return period of 0.5 blocks has no meaning: the period must be above 1.
    match gev_return_level(0.5_f64, 10.0, 2.0, 0.1) {
        Ok(level) => println!("return level: {level}"),
        Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),
        Err(error) => println!("other error: {error}"),
    }
    Ok(out)
}

fn readme_example_3() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_pdf;
    let density = gev_pdf(12.0_f64, 10.0, 2.0, 0.1)?;
    println!("{density:.6}");
    Ok(out)
}

fn readme_example_4() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_ln_pdf;
    let score = gev_ln_pdf(12.0_f64, 10.0, 2.0, 0.1)?;
    println!("{score:.6}");
    Ok(out)
}

fn readme_example_5() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_cdf;
    let probability = gev_cdf(12.0_f64, 10.0, 2.0, 0.1)?;
    println!("{probability:.6}");
    Ok(out)
}

fn readme_example_6() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_sf;
    let probability = gev_sf(18.0_f64, 10.0, 2.0, 0.1)?;
    println!("{probability:.6}");
    Ok(out)
}

fn readme_example_7() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_quantile;
    let value = gev_quantile(0.5_f64, 10.0, 2.0, 0.1)?;
    println!("{value:.6}");
    Ok(out)
}

fn readme_example_8() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_pdf;
    let density = gpd_pdf(12.0_f64, 10.0, 2.0, 0.1)?;
    println!("{density:.6}");
    Ok(out)
}

fn readme_example_9() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_ln_pdf;
    let score = gpd_ln_pdf(12.0_f64, 10.0, 2.0, 0.1)?;
    println!("{score:.6}");
    Ok(out)
}

fn readme_example_10() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_cdf;
    let probability = gpd_cdf(12.0_f64, 10.0, 2.0, 0.1)?;
    println!("{probability:.6}");
    Ok(out)
}

fn readme_example_11() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_sf;
    let probability = gpd_sf(18.0_f64, 10.0, 2.0, 0.1)?;
    println!("{probability:.6}");
    Ok(out)
}

fn readme_example_12() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_quantile;
    let value = gpd_quantile(0.9_f64, 10.0, 2.0, 0.1)?;
    println!("{value:.6}");
    Ok(out)
}

fn readme_example_13() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_mean;
    let mean = gev_mean(10.0_f64, 2.0, 0.1)?;
    println!("{mean:.6}");
    Ok(out)
}

fn readme_example_14() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_variance;
    let variance = gev_variance(10.0_f64, 2.0, 0.1)?;
    println!("{variance:.6}");
    Ok(out)
}

fn readme_example_15() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_mean;
    let mean = gpd_mean(10.0_f64, 2.0, 0.1)?;
    println!("{mean:.6}");
    Ok(out)
}

fn readme_example_16() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_variance;
    let variance = gpd_variance(10.0_f64, 2.0, 0.1)?;
    println!("{variance:.6}");
    Ok(out)
}

fn readme_example_17() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_l_moments;
    let moments = gev_l_moments(10.0_f64, 2.0, 0.1)?;
    println!(
        "l1={:.4} l2={:.4} l3={:.4} t3={:.4}",
        moments.l1, moments.l2, moments.l3, moments.t3
    );
    Ok(out)
}

fn readme_example_18() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_l_moments;
    let moments = gpd_l_moments(10.0_f64, 2.0, 0.1)?;
    println!(
        "l1={:.4} l2={:.4} l3={:.4} t3={:.4}",
        moments.l1, moments.l2, moments.l3, moments.t3
    );
    Ok(out)
}

fn readme_example_19() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::sample_l_moments;
    // Yearly maximum river levels in metres, in ascending order.
    let data = [
        8.1_f64, 9.0, 9.4, 9.9, 10.3, 10.8, 11.2, 11.9, 12.7, 13.8, 15.6, 18.9,
    ];
    let moments = sample_l_moments(&data)?;
    println!(
        "l1={:.4} l2={:.4} l3={:.4} t3={:.4}",
        moments.l1, moments.l2, moments.l3, moments.t3
    );
    Ok(out)
}

fn readme_example_20() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_fit_pwm;
    // Yearly maximum river levels in metres, in ascending order.
    let data = [
        8.1_f64, 9.0, 9.4, 9.9, 10.3, 10.8, 11.2, 11.9, 12.7, 13.8, 15.6, 18.9,
    ];
    let fit = gev_fit_pwm(&data)?;
    println!(
        "loc={:.4} scale={:.4} shape={:.4}",
        fit.loc, fit.scale, fit.shape
    );
    Ok(out)
}

fn readme_example_21() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_fit_pwm;
    // Rainfall in mm that passed the threshold of 10 mm, in ascending order.
    let data = [10.4_f64, 10.9, 11.5, 12.2, 13.1, 14.3, 16.0, 19.2];
    let fit = gpd_fit_pwm(&data, 10.0)?;
    println!(
        "loc={:.4} scale={:.4} shape={:.4}",
        fit.loc, fit.scale, fit.shape
    );
    Ok(out)
}

fn readme_example_22() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_fit_mle;
    // Yearly maximum river levels in metres, in any order.
    let data = [
        11.2_f64, 9.0, 18.9, 10.3, 8.1, 12.7, 9.9, 15.6, 10.8, 9.4, 13.8, 11.9,
    ];
    let fit = gev_fit_mle(&data)?;
    println!(
        "loc={:.4} scale={:.4} shape={:.4}",
        fit.loc, fit.scale, fit.shape
    );
    Ok(out)
}

fn readme_example_23() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_fit_mle;
    // Rainfall in mm that passed the threshold of 10 mm, in any order.
    let data = [12.2_f64, 10.4, 16.0, 11.5, 19.2, 10.9, 14.3, 13.1];
    let fit = gpd_fit_mle(&data, 10.0)?;
    println!(
        "loc={:.4} scale={:.4} shape={:.4}",
        fit.loc, fit.scale, fit.shape
    );
    Ok(out)
}

fn readme_example_24() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_log_likelihood;
    let data = [
        11.2_f64, 9.0, 18.9, 10.3, 8.1, 12.7, 9.9, 15.6, 10.8, 9.4, 13.8, 11.9,
    ];
    let score = gev_log_likelihood(&data, 10.0, 2.0, 0.1)?;
    println!("{score:.4}");
    Ok(out)
}

fn readme_example_25() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_log_likelihood;
    let data = [12.2_f64, 10.4, 16.0, 11.5, 19.2, 10.9, 14.3, 13.1];
    let score = gpd_log_likelihood(&data, 10.0, 2.0, 0.1)?;
    println!("{score:.4}");
    Ok(out)
}

fn readme_example_26() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gev_return_level;
    let level = gev_return_level(100.0_f64, 10.0, 2.0, 0.1)?;
    println!("{level:.4}");
    Ok(out)
}

fn readme_example_27() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_return_level;
    // 365 observations per year, 5 % of them above the threshold: a 100-year level.
    let level = gpd_return_level(36500.0_f64, 0.05, 10.0, 2.0, 0.1)?;
    println!("{level:.4}");
    Ok(out)
}

fn readme_example_28() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::mean_excess;
    let data = [12.2_f64, 10.4, 16.0, 11.5, 19.2, 10.9, 14.3, 13.1];
    let excess = mean_excess(&data, 12.0)?;
    println!("{excess:.4}");
    Ok(out)
}

fn readme_example_29() -> Result<String, ricemath_extreme::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    use ricemath_extreme::gpd_mean_excess;
    let excess = gpd_mean_excess(14.0_f64, 10.0, 2.0, 0.1)?;
    println!("{excess:.4}");
    Ok(out)
}

const README_EXAMPLES: [fn() -> Result<String, ricemath_extreme::Error>; 29] = [
    readme_example_1,
    readme_example_2,
    readme_example_3,
    readme_example_4,
    readme_example_5,
    readme_example_6,
    readme_example_7,
    readme_example_8,
    readme_example_9,
    readme_example_10,
    readme_example_11,
    readme_example_12,
    readme_example_13,
    readme_example_14,
    readme_example_15,
    readme_example_16,
    readme_example_17,
    readme_example_18,
    readme_example_19,
    readme_example_20,
    readme_example_21,
    readme_example_22,
    readme_example_23,
    readme_example_24,
    readme_example_25,
    readme_example_26,
    readme_example_27,
    readme_example_28,
    readme_example_29,
];

#[test]
fn capture() {
    for (i, f) in README_EXAMPLES.iter().enumerate() {
        eprintln!("OUT {} {:?}", i + 1, f());
    }
}
