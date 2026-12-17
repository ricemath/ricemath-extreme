  !> The kind of a status, one of the rm_* constants.
  integer function error_kind(status)
    integer, intent(in) :: status
    error_kind = int(c_error_kind(int(status, c_int32_t)))
  end function error_kind

  !> The name of the kind of a status, such as invalid_input.
  function error_kind_name(status) result(name)
    integer, intent(in) :: status
    character(len=:), allocatable :: name
    name = from_pointer(c_error_kind_name(int(status, c_int32_t)))
  end function error_kind_name

  !> The name of the input that an error is about; empty when there is none.
  function error_field(detail) result(text)
    type(error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%field)
  end function error_field

  !> The reason of an error in words.
  function error_reason(detail) result(text)
    type(error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%reason)
  end function error_reason

  !> The version of the C library.
  function library_version() result(text)
    character(len=:), allocatable :: text
    text = from_pointer(c_version())
  end function library_version

  ! A negative count never reaches the library: size_t has no sign.
  subroutine reject(code, name, status, detail)
    integer, intent(in) :: code
    character(len=*), intent(in) :: name
    integer, intent(out) :: status
    type(error_detail), intent(inout), optional :: detail
    character(len=*), parameter :: text = 'must not be negative'
    integer :: i
    status = code
    if (.not. present(detail)) return
    detail = error_detail()
    detail%code = int(code, c_int32_t)
    do i = 1, len(name)
      detail%field(i) = name(i:i)
    end do
    do i = 1, len(text)
      detail%reason(i) = text(i:i)
    end do
  end subroutine reject

  function from_chars(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i
    text = ''
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      text = text // chars(i)
    end do
  end function from_chars

  function from_pointer(pointer) result(text)
    type(c_ptr), intent(in) :: pointer
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    call c_f_pointer(pointer, chars, [c_strlen(pointer)])
    text = from_chars(chars)
  end function from_pointer
