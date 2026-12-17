*> Given input that the C library rejects, when a function is called with CALL, then the caller
*> gets a status and a detail, the output is not written and the program goes on.
identification division.
program-id. errors.
data division.
working-storage section.
copy rmconst.
copy rmdetail.
copy rmparams.
copy rmlmom.
copy rmparamf.
01 sample-tab.
   05 sample comp-2 occurs 5.
01 none-len binary-double unsigned value 0.
01 five-len binary-double unsigned value 5.
01 x comp-2.
01 loc comp-2.
01 scale comp-2.
01 shape comp-2.
01 p comp-2.
01 xf comp-1.
01 locf comp-1.
01 scalef comp-1.
01 shapef comp-1.
01 outf1 comp-1.
01 rc binary-long.
01 kind binary-long.
01 ptr usage pointer.
01 nullp usage pointer value null.
01 expected-code binary-long.
linkage section.
01 name-txt pic x(64).

procedure division.
main.
    move 10 to x
    move 10 to loc
    move 2 to shape
    compute shape = 0.1
    *> A scale below 0: kind invalid_input, the field is named, the output is not written.
    move -2 to scale
    move 12345 to p
    call "rm_extreme_gev_cdf" using by value x loc scale shape
        by reference p by reference rm-extreme-error-detail returning rc
    end-call
    perform kind-of
    perform check-invalid-input
    if rm-detail-field(1:5) not = "scale" or rm-detail-field(6:1) not = low-value
        perform fail-field
    end-if
    if rm-detail-reason = spaces or rm-detail-reason(1:1) = low-value
        perform fail-reason
    end-if
    if p not = 12345
        display "FAIL output written on error"
        stop run returning 1
    end-if
    call "rm_extreme_error_kind_name" using by value rc returning ptr end-call
    set address of name-txt to ptr
    if name-txt(1:13) not = "invalid_input" or name-txt(14:1) not = low-value
        display "FAIL kind name"
        stop run returning 1
    end-if

    *> The same with a float (COMP-1, BY VALUE) and the zero scale.
    move 12 to xf
    move 10 to locf
    move 0 to scalef
    move 0.1 to shapef
    call "rm_extreme_gev_cdf_f32" using by value xf locf scalef shapef
        by reference outf1 by reference rm-extreme-error-detail returning rc
    end-call
    perform kind-of
    perform check-invalid-input

    *> An empty sample has a non-null pointer and length 0.
    call "rm_extreme_gev_fit_pwm" using by reference sample-tab by value none-len
        by reference rm-params by reference rm-extreme-error-detail returning rc
    end-call
    perform kind-of
    perform check-invalid-input
    if rm-detail-field(1:4) not = "data"
        perform fail-field
    end-if

    *> A null output pointer gives kind null_pointer and the position of the pointer (4).
    move 2 to scale
    call "rm_extreme_gev_cdf" using by value x loc scale shape
        by value nullp by reference rm-extreme-error-detail returning rc
    end-call
    perform kind-of
    compute expected-code = RM-EXTREME-NULL-POINTER + 256 * 5
    if kind not = RM-EXTREME-NULL-POINTER or rc not = expected-code
        display "FAIL null pointer: " rc
        stop run returning 1
    end-if

    *> A good call after the errors clears the detail. A null detail is allowed.
    move 12 to x
    call "rm_extreme_gev_cdf" using by value x loc scale shape
        by reference p by reference rm-extreme-error-detail returning rc
    end-call
    if rc not = RM-EXTREME-OK or rm-detail-code not = 0 or rm-detail-set not = 0
        or p <= 0 or p >= 1
        display "FAIL good call: " rc
        stop run returning 1
    end-if
    move 0 to p
    call "rm_extreme_gev_cdf" using by value x loc scale shape
        by reference p by value nullp returning rc
    end-call
    if rc not = RM-EXTREME-OK or p <= 0
        display "FAIL null detail: " rc
        stop run returning 1
    end-if

    *> The L-moments of a sample, into the struct of the copybook.
    move 1 to sample(1)
    move 2 to sample(2)
    move 4 to sample(3)
    move 7 to sample(4)
    move 11 to sample(5)
    call "rm_extreme_sample_l_moments" using by reference sample-tab by value five-len
        by reference rm-lmom by reference rm-extreme-error-detail returning rc
    end-call
    if rc not = RM-EXTREME-OK or rm-lmom-l1 < 4.99 or rm-lmom-l1 > 5.01
        display "FAIL l-moments: " rc " " rm-lmom-l1
        stop run returning 1
    end-if
    display "errors: ok"
    stop run returning 0.

kind-of.
    call "rm_extreme_error_kind" using by value rc returning kind end-call.

check-invalid-input.
    if kind not = RM-EXTREME-INVALID-INPUT or rm-detail-code not = rc
        display "FAIL kind: " kind " code " rc
        stop run returning 1
    end-if.

fail-field.
    display "FAIL field: " rm-detail-field
    stop run returning 1.

fail-reason.
    display "FAIL reason is empty"
    stop run returning 1.

end program errors.
