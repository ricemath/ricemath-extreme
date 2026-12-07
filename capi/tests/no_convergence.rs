//! C witness of the Newton iteration limit: the MLE fits return the Rust `NoConvergence` kind.
#[cfg(test)]
mod tests {
    use ricemath_extreme::{Error, Float, gev_fit_mle, gpd_fit_mle};
    use ricemath_extreme_capi::*;

    fn blank() -> RmExtremeErrorDetail {
        RmExtremeErrorDetail {
            code: -1,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }

    fn marker<T: Float>() -> RmExtremeParams<T> {
        let m = T::from_f64(123.25);
        RmExtremeParams {
            loc: m,
            scale: m,
            shape: m,
        }
    }

    #[test]
    fn mle_iteration_limit_is_no_convergence_through_c() {
        // Given the inputs of tests/sverif/iteration_limit_witness.rs, when C fits them,
        // then the kind is NoConvergence as in Rust, in both widths, and the output is kept.
        let start = std::time::Instant::now();
        let gev = [0.5_f64, 0.5, 0.5, 100.0, 100.0];
        let gpd = [1.0_f64, 2.0, 3.0, 4.0, 1000.0, 1e6];
        assert!(matches!(
            gev_fit_mle(&gev),
            Err(Error::NoConvergence { .. })
        ));
        assert!(matches!(
            gpd_fit_mle(&gpd, 0.0),
            Err(Error::NoConvergence { .. })
        ));
        let g32 = gev.map(f32::from_f64);
        let p32 = gpd.map(f32::from_f64);
        let mut detail = blank();
        let mut out = marker::<f64>();
        // SAFETY: the data, output and detail storage is live and valid for the call.
        let gev_code = unsafe {
            rm_extreme_gev_fit_mle(gev.as_ptr(), gev.len(), &raw mut out, &raw mut detail)
        };
        // SAFETY: the data, output and detail storage is live and valid for the call.
        let gpd_code = unsafe {
            rm_extreme_gpd_fit_mle(gpd.as_ptr(), gpd.len(), 0.0, &raw mut out, &raw mut detail)
        };
        let codes = [gev_code, gpd_code];
        assert_eq!(out, marker::<f64>());
        let mut out32 = marker::<f32>();
        // SAFETY: the data, output and detail storage is live and valid for the call.
        let gev32_code = unsafe {
            rm_extreme_gev_fit_mle_f32(g32.as_ptr(), g32.len(), &raw mut out32, &raw mut detail)
        };
        // SAFETY: the data, output and detail storage is live and valid for the call.
        let gpd32_code = unsafe {
            rm_extreme_gpd_fit_mle_f32(
                p32.as_ptr(),
                p32.len(),
                0.0,
                &raw mut out32,
                &raw mut detail,
            )
        };
        let codes32 = [gev32_code, gpd32_code];
        assert_eq!(out32, marker::<f32>());
        for code in codes.into_iter().chain(codes32) {
            assert_eq!(code & 0xff, RM_EXTREME_NO_CONVERGENCE, "code {code}");
        }
        assert!(start.elapsed().as_secs() < 5);
    }
}
