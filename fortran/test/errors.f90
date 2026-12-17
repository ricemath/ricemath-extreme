! Given input that the C library rejects, when a subroutine is called, then the caller gets
! a status and a detail, the outputs are NaN and the program goes on.
program errors
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_extreme
  implicit none
  real(c_double) :: p, info(3, 3), empty(0), unsorted(3)
  real(c_float) :: p32
  type(params) :: fit
  type(error_detail) :: detail
  integer(c_size_t) :: clusters
  integer :: status

  call gev_cdf(12.0_c_double, 10.0_c_double, -2.0_c_double, 0.1_c_double, p, status, detail)
  call check(error_kind(status) == rm_invalid_input, 'negative scale: kind')
  call check(error_kind_name(status) == 'invalid_input', 'negative scale: kind name')
  call check(error_field(detail) == 'scale', 'negative scale: field')
  call check(len(error_reason(detail)) > 0, 'negative scale: reason')
  call check(ieee_is_nan(p), 'negative scale: NaN')

  call gev_cdf_f32(12.0_c_float, 10.0_c_float, 0.0_c_float, 0.1_c_float, p32, status)
  call check(error_kind(status) == rm_invalid_input .and. ieee_is_nan(p32), 'f32 zero scale')

  call gev_fit_pwm(empty, fit, status, detail)
  call check(error_kind(status) == rm_invalid_input, 'empty sample: kind')
  call check(error_field(detail) == 'data', 'empty sample: field')
  call check(ieee_is_nan(fit%loc) .and. ieee_is_nan(fit%shape), 'empty sample: NaN')

  unsorted = [3.0_c_double, 1.0_c_double, 2.0_c_double]
  call gev_fit_pwm(unsorted, fit, status)
  call check(status /= rm_ok, 'unsorted sample')

  call gev_observed_information(empty, 0.0_c_double, 1.0_c_double, 0.0_c_double, info, status)
  call check(status /= rm_ok .and. all(ieee_is_nan(info)), 'empty sample: matrix')

  call runs_cluster_count(unsorted, 0.0_c_double, -1, clusters, status, detail)
  call check(error_kind(status) == rm_invalid_input .and. clusters == 0, 'negative run: kind')
  call check(error_field(detail) == 'run', 'negative run: field')

  call gev_cdf(12.0_c_double, 10.0_c_double, 2.0_c_double, 0.1_c_double, p, status, detail)
  call check(status == rm_ok .and. p > 0 .and. p < 1, 'a good call after the errors')
  call check(detail%code == 0 .and. error_field(detail) == '', 'detail is cleared')
  call check(len(library_version()) > 0, 'version')
  print '(a)', 'errors: ok'

contains

  subroutine check(condition, label)
    logical, intent(in) :: condition
    character(len=*), intent(in) :: label
    if (.not. condition) then
      print '(a)', 'FAIL ' // label
      error stop 1
    end if
  end subroutine check

end program errors
