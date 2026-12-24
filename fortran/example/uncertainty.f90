program uncertainty
  use ricemath_extreme
  implicit none
  type(measured_out) :: level
  type(error_detail) :: detail
  real(c_double) :: gradient(4), plain
  integer :: status

  ! The plain call, as before.
  call gev_return_level(100.0_c_double, 10.0_c_double, 2.0_c_double, 0.1_c_double, plain, status)

  ! The same call with a standard deviation for each input, in the same order.
  call gev_return_level(measured(100.0_c_double), measured(10.0_c_double, 0.5_c_double), &
                        measured(2.0_c_double, 0.2_c_double), measured(0.1_c_double, 0.02_c_double), &
                        level, status, detail, gradient=gradient)
  if (status /= rm_ok) error stop 'return level failed'
  print '(a,f0.6)', 'plain: ', plain
  print '(a,f0.6)', 'measured value: ', level%value
  print '(a,f0.6)', 'standard deviation: ', level%std_dev
  print '(2a)', 'note: ', note_text(level)

  ! A scale of 1 with a deviation of 0.6 is close to its limit of 0. The call still succeeds.
  call gev_cdf(measured(1.0_c_double), measured(0.0_c_double), &
               measured(1.0_c_double, 0.6_c_double), measured(0.1_c_double), level, status)
  print '(a,i0)', 'status: ', status
  print '(2a)', 'note: ', note_text(level)
end program uncertainty
