!> Extreme value statistics for Fortran: a binding of the ricemath-extreme C library.
!> Each subroutine sets status (0: success). A failed call sets its real outputs to NaN
!> (a count to 0) and never stops the program.
module ricemath_extreme
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  implicit none
  private

  integer, parameter, public :: rm_ok = 0
  integer, parameter, public :: rm_invalid_input = 1
  integer, parameter, public :: rm_no_value = 2
  integer, parameter, public :: rm_no_convergence = 3
  integer, parameter, public :: rm_null_pointer = 4
  integer, parameter, public :: rm_panic = 5
  integer, parameter, public :: rm_unknown_error = 6

  public :: c_double, c_float, c_size_t
  public :: error_kind, error_kind_name, error_field, error_reason, library_version

  !> The layout of rm_extreme_error_detail.
  type, bind(c), public :: error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type error_detail
