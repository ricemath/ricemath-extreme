identification division.
program-id. uncertain-example.
data division.
working-storage section.
copy rmconst.
copy rmdetail.
copy rmuncert.
01 rc binary-long.
01 ptr usage pointer.
01 note-txt pic x(128) based.
01 text-line pic x(128).
01 sd-keep pic x(32).
01 saved.
   05 saved-sd comp-2 occurs 4.
01 which pic x(12).
01 i binary-long.
01 shown pic -(5)9.9(6).

procedure division.
main.
    *> The plain call: a return level. Its call and result do not change.
    *> The uncertain call: the same inputs in plain order, each with a deviation.
    move 100 to rm-gev-return-level-u-value(1)
    move 10 to rm-gev-return-level-u-value(2)
    move 2 to rm-gev-return-level-u-value(3)
    move 0.1 to rm-gev-return-level-u-value(4)
    move 0 to rm-gev-return-level-u-std-dev(1)
    move 0.5 to rm-gev-return-level-u-std-dev(2)
    move 0.2 to rm-gev-return-level-u-std-dev(3)
    move 0.05 to rm-gev-return-level-u-std-dev(4)
    *> Null correlation (OMITTED) means the inputs are independent.
    call "rm_extreme_gev_return_level_propagate" using
        by reference rm-gev-return-level-u-values rm-gev-return-level-u-std-devs
        omitted rm-gev-return-level-u-out rm-gev-return-level-u-gradient
        rm-extreme-error-detail returning rc
    end-call
    if rc not = RM-EXTREME-OK
        display "return level failed"
        stop run returning 1
    end-if
    move rm-gev-return-level-u-out-value to shown
    display "return level:" shown
    move rm-gev-return-level-u-out-std-dev to shown
    display "std_dev:" shown
    move rm-gev-return-level-u-grad(2) to shown
    display "d/d loc:" shown
    display "note: " rm-gev-return-level-u-out-note

    *> A near limit: a scale of 1 with a deviation of 0.6 reaches the bound at 0.
    move 1 to rm-gev-cdf-u-value(1)
    move 0 to rm-gev-cdf-u-value(2)
    move 1 to rm-gev-cdf-u-value(3)
    move 0.1 to rm-gev-cdf-u-value(4)
    move 0 to rm-gev-cdf-u-std-dev(1) rm-gev-cdf-u-std-dev(2) rm-gev-cdf-u-std-dev(4)
    move 0.6 to rm-gev-cdf-u-std-dev(3)
    perform run-cdf
    call "rm_extreme_note_text" using by value rm-gev-cdf-u-out-note returning ptr end-call
    set address of note-txt to ptr
    unstring note-txt delimited by low-value into text-line
    display "note text: " function trim(text-line trailing)
    *> The call gives the kind. Name the input: run again with one deviation at a time.
    perform varying i from 1 until i > 4
        move rm-gev-cdf-u-std-dev(i) to saved-sd(i)
        move 0 to rm-gev-cdf-u-std-dev(i)
    end-perform
    move spaces to which
    perform varying i from 1 until i > 4
        move saved-sd(i) to rm-gev-cdf-u-std-dev(i)
        perform run-cdf
        if rm-gev-cdf-u-out-note not = 0 move rm-gev-cdf-u-name(i) to which end-if
        move 0 to rm-gev-cdf-u-std-dev(i)
    end-perform
    display "near_limit input: " function trim(which trailing)

    *> A bad deviation is an error that names std_dev.
    move -1 to rm-gev-cdf-u-std-dev(1)
    perform run-cdf
    inspect rm-detail-field replacing all low-value by space
    display "error field: " function trim(rm-detail-field trailing)
    stop run returning 0.

run-cdf.
    call "rm_extreme_gev_cdf_propagate" using
        by reference rm-gev-cdf-u-values rm-gev-cdf-u-std-devs
        omitted rm-gev-cdf-u-out rm-gev-cdf-u-gradient
        rm-extreme-error-detail returning rc
    end-call.

end program uncertain-example.
