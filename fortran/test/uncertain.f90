! Measured calls: the generic procedures, the C propagate calls, notes and the plain calls.
! Given a measured call, when it runs, then it agrees with the plain call and the reference file.
module uncertain_support
  use ricemath_extreme
  implicit none
contains
  ! Call the measured form of one procedure by name; v holds the inputs, s the deviations.
  subroutine call_measured(name, v, s, out, grad, status, detail, correlation)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: v(:), s(:)
    type(measured_out), intent(out) :: out
    real(c_double), intent(out) :: grad(:)
    integer, intent(out) :: status
    type(error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: correlation(:, :)
    type(measured) :: m(size(v))
    integer :: i
    do i = 1, size(v)
      m(i) = measured(v(i), s(i))
    end do
    select case (name)
    case ('gev_pdf')
      call gev_pdf(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gev_ln_pdf')
      call gev_ln_pdf(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gev_cdf')
      call gev_cdf(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gev_sf')
      call gev_sf(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gev_quantile')
      call gev_quantile(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gpd_pdf')
      call gpd_pdf(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gpd_ln_pdf')
      call gpd_ln_pdf(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gpd_cdf')
      call gpd_cdf(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gpd_sf')
      call gpd_sf(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gpd_quantile')
      call gpd_quantile(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gev_mean')
      call gev_mean(m(1), m(2), m(3), out, status, detail, correlation, grad)
    case ('gev_variance')
      call gev_variance(m(1), m(2), m(3), out, status, detail, correlation, grad)
    case ('gpd_mean')
      call gpd_mean(m(1), m(2), m(3), out, status, detail, correlation, grad)
    case ('gpd_variance')
      call gpd_variance(m(1), m(2), m(3), out, status, detail, correlation, grad)
    case ('gev_return_level')
      call gev_return_level(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case ('gpd_return_level')
      call gpd_return_level(m(1), m(2), m(3), m(4), m(5), out, status, detail, correlation, grad)
    case ('gpd_mean_excess')
      call gpd_mean_excess(m(1), m(2), m(3), m(4), out, status, detail, correlation, grad)
    case default
      error stop 'unknown procedure ' // name
    end select
  end subroutine call_measured

  ! The plain call of the same procedure, to compare bits.
  subroutine call_plain(name, v, out, status)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: v(:)
    real(c_double), intent(out) :: out
    integer, intent(out) :: status
    select case (name)
    case ('gev_pdf')
      call gev_pdf(v(1), v(2), v(3), v(4), out, status)
    case ('gev_cdf')
      call gev_cdf(v(1), v(2), v(3), v(4), out, status)
    case ('gev_quantile')
      call gev_quantile(v(1), v(2), v(3), v(4), out, status)
    case ('gpd_pdf')
      call gpd_pdf(v(1), v(2), v(3), v(4), out, status)
    case ('gev_mean')
      call gev_mean(v(1), v(2), v(3), out, status)
    case ('gev_return_level')
      call gev_return_level(v(1), v(2), v(3), v(4), out, status)
    case ('gpd_return_level')
      call gpd_return_level(v(1), v(2), v(3), v(4), v(5), out, status)
    case default
      out = 0
      status = -1
    end select
  end subroutine call_plain
end module uncertain_support

program uncertain
  use, intrinsic :: iso_fortran_env, only: int64
  use ricemath_extreme
  use uncertain_support
  implicit none
  integer :: failures

  failures = 0
  call plain_and_reference()
  call covariance_and_exact()
  call validation_and_limits()
  call single_precision()
  if (failures /= 0) then
    print '(a,i0,a)', 'uncertain: ', failures, ' check(s) failed'
    error stop 1
  end if
  print '(a)', 'uncertain: all checks passed'

contains

  subroutine check(ok, text)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: text
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAILED: ', text
    end if
  end subroutine check

  ! Scenario: Plain Fortran compatibility and reference agreement.
  subroutine plain_and_reference()
    character(len=2048) :: line
    character(len=64) :: name
    real(c_double) :: values(32), grad(8), plain, tol, want
    type(measured_out) :: out
    type(error_detail) :: detail
    integer :: unit, ios, n, i, status, pstatus, rows, tab
    character(len=:), allocatable :: rest

    rows = 0
    open (newunit=unit, file='../tests/data/uncertain_reference.tsv', status='old', action='read')
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      tab = index(line, achar(9))
      name = line(1:tab - 1)
      select case (trim(name))
      case ('gev_pdf', 'gev_ln_pdf', 'gev_cdf', 'gev_sf', 'gev_quantile', 'gpd_pdf', 'gpd_ln_pdf', &
            'gpd_cdf', 'gpd_sf', 'gpd_quantile', 'gev_mean', 'gev_variance', 'gpd_mean', &
            'gpd_variance', 'gev_return_level', 'gpd_return_level', 'gpd_mean_excess')
      case default
        cycle
      end select
      rest = trim(line(tab + 1:))
      do i = 1, len(rest)
        if (rest(i:i) == achar(9)) rest(i:i) = ' '
      end do
      n = count_numbers(rest) / 2
      read (rest, *) values(1:2 * n)
      call call_measured(trim(name), values(1:n), 0 * values(1:n), out, grad, status, detail)
      call check(status == 0, 'status ok: ' // trim(name))
      call call_plain(trim(name), values(1:n), plain, pstatus)
      if (pstatus == 0) then
        call check(transfer(out%value, 0_int64) == transfer(plain, 0_int64), 'nominal bits: ' // trim(name))
      end if
      call check(out%std_dev == 0, 'exact inputs: zero deviation ' // trim(name))
      call check(out%note_kind == rm_note_none, 'no note ' // trim(name))
      do i = 1, n
        want = values(n + i)
        tol = 1.0e-9_c_double * max(abs(want), 1.0e-6_c_double) + 1.0e-14_c_double
        call check(abs(grad(i) - want) <= tol, 'gradient ' // trim(name))
      end do
      rows = rows + 1
    end do
    close (unit)
    call check(rows > 150, 'reference rows read')
  end subroutine plain_and_reference

  integer function count_numbers(text) result(k)
    character(len=*), intent(in) :: text
    integer :: i
    logical :: inside
    k = 0
    inside = .false.
    do i = 1, len(text)
      if (text(i:i) /= ' ' .and. .not. inside) k = k + 1
      inside = text(i:i) /= ' '
    end do
  end function count_numbers

  ! Scenario: Fortran covariance and exact inputs.
  subroutine covariance_and_exact()
    real(c_double) :: v(4), s(4), g(4), id(4, 4), cr(4, 4), sum_id, sum_cr
    type(measured_out) :: a, b, c
    type(error_detail) :: detail
    integer :: status, i, j

    v = [100.0_c_double, 10.0_c_double, 2.0_c_double, 0.1_c_double]
    s = [0.0_c_double, 0.5_c_double, 0.2_c_double, 0.02_c_double]
    id = 0
    do i = 1, 4
      id(i, i) = 1
    end do
    call call_measured('gev_return_level', v, s, a, g, status, detail)
    call check(status == 0, 'default correlation call')
    sum_id = 0
    do i = 1, 4
      sum_id = sum_id + (g(i) * s(i))**2
    end do
    call check(abs(a%std_dev - sqrt(sum_id)) <= 1.0e-12_c_double * sum_id**0.5, 'identity is the default')
    call call_measured('gev_return_level', v, s, b, g, status, detail, id)
    call check(transfer(a%std_dev, 0_int64) == transfer(b%std_dev, 0_int64), 'explicit identity equals default')
    cr = id
    cr(2, 3) = 0.6_c_double
    cr(3, 2) = 0.6_c_double
    call call_measured('gev_return_level', v, s, c, g, status, detail, cr)
    sum_cr = 0
    do i = 1, 4
      do j = 1, 4
        sum_cr = sum_cr + g(i) * g(j) * s(i) * s(j) * cr(i, j)
      end do
    end do
    call check(status == 0, 'correlated call')
    call check(abs(c%std_dev - sqrt(sum_cr)) <= 1.0e-12_c_double * sqrt(sum_cr), 'full covariance sum')
    call check(c%std_dev /= a%std_dev, 'a link changes the result')
    s = 0
    call call_measured('gev_return_level', v, s, a, g, status, detail)
    call check(status == 0 .and. a%std_dev == 0, 'all exact inputs give zero')
    call call_measured('gev_return_level', v, s, a, g, status, detail, id(1:3, 1:3))
    call check(status == rm_invalid_input .and. error_field(detail) == 'correlation', 'wrong matrix size')
  end subroutine covariance_and_exact

  ! Scenario: Fortran validation and input limits.
  subroutine validation_and_limits()
    real(c_double) :: v(3), s(3), g(3), v4(4), s4(4), g4(4), nanv
    type(measured_out) :: out
    type(error_detail) :: detail
    integer :: status

    v = [10.0_c_double, 2.0_c_double, 0.1_c_double]
    s = [0.0_c_double, -1.0_c_double, 0.0_c_double]
    call call_measured('gev_mean', v, s, out, g, status, detail)
    call check(mod(status, 256) == rm_invalid_std_dev, 'negative deviation status')
    call check(error_field(detail) == 'std_dev', 'negative deviation names std_dev')
    call check(out%value /= out%value, 'no output on error')
    nanv = huge(nanv)
    nanv = nanv * 2
    s = [0.0_c_double, nanv, 0.0_c_double]
    call call_measured('gev_mean', v, s, out, g, status, detail)
    call check(mod(status, 256) == rm_invalid_std_dev, 'infinite deviation status')
    s = 0
    v(2) = -2.0_c_double
    call call_measured('gev_mean', v, s, out, g, status, detail)
    call check(status == rm_invalid_input .and. error_field(detail) == 'scale', 'core error keeps reason')
    call check(len(error_reason(detail)) > 0, 'core error has a reason')
    ! The scale is 1 and its deviation 0.6: the bound at 0 is within two deviations.
    v4 = [1.0_c_double, 0.0_c_double, 1.0_c_double, 0.1_c_double]
    s4 = [0.0_c_double, 0.0_c_double, 0.6_c_double, 0.0_c_double]
    call call_measured('gev_cdf', v4, s4, out, g4, status, detail)
    print '(a,i0,2(a,i0),2a)', 'debug status ', status, ' kind ', out%note_kind, ' pos ', &
      out%note_position, ' name ', out%note_input
    call check(status == 0, 'near limit call succeeds')
    call check(out%note_kind == rm_note_near_limit, 'near limit note kind')
    call check(out%note_input == 'scale' .and. out%note_position == 3, 'note names the input')
    call check(index(note_text(out), 'scale') > 0 .and. index(note_text(out), 'near_limit') > 0, 'note text')
    call check(out%value == out%value .and. out%std_dev == out%std_dev, 'near limit gives full result')
  end subroutine validation_and_limits

  subroutine single_precision()
    type(measured_out_f32) :: out
    real(c_float) :: g(4), plain
    type(error_detail) :: detail
    integer :: status
    call gev_cdf_f32(measured_f32(1.2_c_float, 0.0_c_float), measured_f32(0.5_c_float, 0.0_c_float), &
                     measured_f32(1.5_c_float, 0.0_c_float), measured_f32(-0.3_c_float, 0.0_c_float), &
                     out, status, detail, gradient=g)
    call check(status == 0, 'f32 measured call')
    call gev_cdf_f32(1.2_c_float, 0.5_c_float, 1.5_c_float, -0.3_c_float, plain, status)
    call check(status == 0 .and. plain == out%value, 'f32 nominal matches plain')
    call check(note_text(out) == 'no issue', 'f32 note text')
  end subroutine single_precision
end program uncertain
