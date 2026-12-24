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
  !> The status of a measured call whose standard deviation is not finite or is negative.
  !> The detail names the field std_dev.
  integer, parameter, public :: rm_invalid_std_dev = 7
  !> The kinds of a note on an output.
  integer, parameter, public :: rm_note_none = 0
  integer, parameter, public :: rm_note_near_limit = 1
  integer, parameter, public :: rm_note_unavailable = 2

  public :: c_double, c_float, c_size_t
  public :: note_text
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

  !> An input with its standard deviation. A standard deviation of 0 is an exact input.
  type, bind(c), public :: measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type measured

  type, bind(c), public :: measured_f32
    real(c_float) :: value = 0
    real(c_float) :: std_dev = 0
  end type measured_f32

  !> An output: value, standard deviation and the note components.
  !> note_kind is rm_note_none, rm_note_near_limit or rm_note_unavailable.
  !> note_position is the 1-based position of the input that the note names (0: none).
  !> note_input is the name of that input; note_text(out) gives the sentence.
  type, public :: measured_out
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer :: note_kind = 0
    integer :: note_position = 0
    character(len=12) :: note_input = ''
  end type measured_out

  type, public :: measured_out_f32
    real(c_float) :: value = 0
    real(c_float) :: std_dev = 0
    integer :: note_kind = 0
    integer :: note_position = 0
    character(len=12) :: note_input = ''
  end type measured_out_f32

  !> The text of the note of an output.
  interface note_text
    module procedure note_text_f64, note_text_f32
  end interface note_text

  !> The layout of rm_measured_out and rm_measured_out_f32.
  type, bind(c) :: c_out
    real(c_double) :: value, std_dev
    integer(c_int32_t) :: note
  end type c_out

  type, bind(c) :: c_out_f32
    real(c_float) :: value, std_dev
    integer(c_int32_t) :: note
  end type c_out_f32
