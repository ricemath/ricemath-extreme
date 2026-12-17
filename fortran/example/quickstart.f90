program quickstart
  use ricemath_extreme
  implicit none
  real(c_double) :: level, chance
  type(error_detail) :: detail
  integer :: status

  ! The level that one block in 100 passes, then the chance to pass it.
  call gev_return_level(100.0_c_double, 10.0_c_double, 2.0_c_double, 0.1_c_double, level, status)
  if (status /= rm_ok) error stop 'return level failed'
  call gev_sf(level, 10.0_c_double, 2.0_c_double, 0.1_c_double, chance, status)
  if (status /= rm_ok) error stop 'exceedance probability failed'
  print '(a,f0.6)', 'return level: ', level
  print '(a,f0.6)', 'exceedance probability: ', chance

  ! A scale below 0 is an error. The program goes on.
  call gev_cdf(12.0_c_double, 10.0_c_double, -2.0_c_double, 0.1_c_double, chance, status, detail)
  print '(5a)', 'error: ', error_kind_name(status), ' (', error_field(detail), ')'
  print '(a)', error_reason(detail)
end program quickstart
