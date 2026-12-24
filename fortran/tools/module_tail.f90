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

  !> The text of the note of an output: what to look at, in words.
  function note_text_f64(out) result(text)
    type(measured_out), intent(in) :: out
    character(len=:), allocatable :: text
    text = describe(out%note_kind, out%note_input)
  end function note_text_f64

  function note_text_f32(out) result(text)
    type(measured_out_f32), intent(in) :: out
    character(len=:), allocatable :: text
    text = describe(out%note_kind, out%note_input)
  end function note_text_f32

  function describe(kind, input) result(text)
    integer, intent(in) :: kind
    character(len=*), intent(in) :: input
    character(len=:), allocatable :: text
    character(len=:), allocatable :: who
    who = ''
    if (len_trim(input) > 0) who = ': ' // trim(input)
    select case (kind)
    case (rm_note_near_limit)
      text = 'near_limit' // who
    case (rm_note_unavailable)
      text = 'unavailable' // who // ' (a nearby seam is a jump)'
    case default
      text = 'no issue'
    end select
  end function describe

  ! Split the note code of C: kind + 256 * (position of the input).
  subroutine decode_note(note, names, kind, position, input)
    integer(c_int32_t), intent(in) :: note
    character(len=*), intent(in) :: names(:)
    integer, intent(out) :: kind, position
    character(len=*), intent(out) :: input
    kind = 0
    position = 0
    input = ''
    if (note < 0) return
    kind = iand(int(note), 255)
    position = int(note) / 256
    if (position >= 1 .and. position <= size(names)) input = names(position)
  end subroutine decode_note

  ! A rejection with a reason of our own.
  subroutine reject_text(code, name, text, status, detail)
    integer, intent(in) :: code
    character(len=*), intent(in) :: name, text
    integer, intent(out) :: status
    type(error_detail), intent(inout), optional :: detail
    integer :: i
    status = code
    if (.not. present(detail)) return
    detail = error_detail()
    detail%code = int(code, c_int32_t)
    do i = 1, min(len(name), 31)
      detail%field(i) = name(i:i)
    end do
    do i = 1, min(len(text), 127)
      detail%reason(i) = text(i:i)
    end do
  end subroutine reject_text
