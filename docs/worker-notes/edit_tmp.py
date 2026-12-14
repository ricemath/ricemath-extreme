p='tests/batch.rs'
s=open(p).read()
s=s.replace('''use common::Out;
use ricemath_extreme::batch::{
    BatchError, batch_kernel,''','''use std::sync::Mutex;

use common::Out;
use ricemath_extreme::batch::{
    BatchError, batch_kernel, force_scalar_kernel,''')
s=s.replace('''#[test]
fn fixture_rows_both_types() {
    fixture_rows::<f64>();
    fixture_rows::<f32>();
}''','''/// Tests that force the kernel run one at a time.
static KERNEL: Mutex<()> = Mutex::new(());

/// Runs `body` with the scalar kernel forced, then with the kernel that the processor gives.
fn both_kernels(body: impl Fn()) {
    let _guard = KERNEL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    body();
    force_scalar_kernel(false);
    let name = batch_kernel();
    assert!(name == "scalar" || (cfg!(feature = "simd") && name == "avx2"));
    body();
}

#[test]
fn fixture_rows_both_types() {
    both_kernels(|| {
        fixture_rows::<f64>();
        fixture_rows::<f32>();
    });
}''')
s=s.replace('''    for n in [0, 1, 63, 64, 65, 200] {
        lanes::<f64>(n);
        lanes::<f32>(n);
    }''','''    both_kernels(|| {
        for n in [0, 1, 3, 4, 5, 63, 64, 65, 200] {
            lanes::<f64>(n);
            lanes::<f32>(n);
        }
    });''')
s=s.replace('(out, batch_kernel()), ([mark; 3], "scalar"));','out, [mark; 3]);')
open(p,'w').write(s)
