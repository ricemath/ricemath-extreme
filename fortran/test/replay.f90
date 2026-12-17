! Replay of the native call stream (made from the repository fixtures) through the module.
! Given a stream row, when the subroutine is called, then status, field and result bits agree.
module replay_dispatch
  use ricemath_extreme
  implicit none
  include 'dispatch.inc'
end module replay_dispatch

program replay
  use, intrinsic :: iso_fortran_env, only: int64, iostat_eor
  use ricemath_extreme
  use replay_dispatch
  implicit none
  character(len=4096) :: path
  character(len=:), allocatable :: line, field, names
  real(c_double), allocatable :: args(:), expected(:)
  real(c_double) :: res(9)
  type(error_detail) :: detail
  integer :: unit, ios, rows, failures, total, index, status, want, n, first(9), count
  integer :: seen(0:function_count - 1, 0:1)
  logical :: single, good

  call get_environment_variable('RICEMATH_EXTREME_RESULTS', path, status=ios)
  if (ios /= 0) error stop 'RICEMATH_EXTREME_RESULTS must name fixture_results.tsv'
  open (newunit=unit, file=trim(path), status='old', action='read')
  rows = 0
  failures = 0
  total = -1
  seen = 0
  do
    call read_line(unit, line, ios)
    if (ios /= 0) exit
    if (line(1:4) == 'END ') then
      read (line(5:), *) total
      exit
    end if
    ! R, type, function, case, arguments, results, status, field
    call split(line, first, count)
    if (count /= 8) error stop 'a stream row needs 8 columns'
    single = column(2) == 'f32'
    field = column(3)
    read (field, *) index
    call hex_list(column(5), args)
    call hex_list(column(6), expected)
    field = column(7)
    read (field, *) want
    call dispatch(index, single, args, res, n, status, detail)
    good = status == want
    field = column(8)
    if (field == '-') field = ''
    if (good .and. status == 0) then
      good = n == size(expected)
      if (good) good = all(transfer(res(1:n), 0_int64, n) == transfer(expected, 0_int64, n))
    else if (good) then
      good = error_field(detail) == field
    end if
    rows = rows + 1
    seen(index, merge(1, 0, single)) = seen(index, merge(1, 0, single)) + 1
    if (.not. good) then
      failures = failures + 1
      if (failures <= 10) then
        names = column(4)
        print '(a,i0,a,a,a,i0,a,i0)', 'FAIL function ', index, ' case ', names, &
          ': status ', status, ', expected ', want
      end if
    end if
  end do
  close (unit)
  print '(a,i0,a,i0,a)', 'replay: ', rows, ' rows, ', failures, ' failures'
  if (rows == 0 .or. rows /= total) error stop 'the stream is incomplete'
  if (any(seen == 0)) error stop 'a function has no row'
  if (failures > 0) error stop 'replay failed'

contains

  subroutine read_line(from, text, state)
    integer, intent(in) :: from
    character(len=:), allocatable, intent(out) :: text
    integer, intent(out) :: state
    character(len=65536) :: chunk
    integer :: length
    text = ''
    do
      read (from, '(a)', advance='no', iostat=state, size=length) chunk
      if (state /= 0 .and. state /= iostat_eor) return
      text = text // chunk(1:length)
      if (state == iostat_eor) exit
    end do
    state = 0
  end subroutine read_line

  ! first(i) is the start of column i; first(count + 1) is one past the end plus one.
  subroutine split(text, starts, found)
    character(len=*), intent(in) :: text
    integer, intent(out) :: starts(9), found
    integer :: i
    found = 1
    starts(1) = 1
    do i = 1, len(text)
      if (text(i:i) == achar(9) .and. found < 8) then
        found = found + 1
        starts(found) = i + 1
      end if
    end do
    starts(found + 1) = len(text) + 2
  end subroutine split

  function column(i) result(text)
    integer, intent(in) :: i
    character(len=:), allocatable :: text
    text = line(first(i):first(i + 1) - 2)
  end function column

  ! Comma-separated 16-digit hexadecimal f64 bit patterns; empty or '-' is no value.
  subroutine hex_list(text, values)
    character(len=*), intent(in) :: text
    real(c_double), allocatable, intent(out) :: values(:)
    integer(int64) :: bits
    integer :: i, amount
    amount = 0
    if (len(text) >= 16) amount = (len(text) + 1) / 17
    allocate (values(amount))
    do i = 1, amount
      read (text(17 * i - 16:17 * i - 1), '(z16)') bits
      values(i) = transfer(bits, values(i))
    end do
  end subroutine hex_list

end program replay
