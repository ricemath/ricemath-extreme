identification division.
program-id. quickstart.
data division.
working-storage section.
copy rmconst.
copy rmdetail.
01 loc comp-2 value 10.
01 scale comp-2 value 2.
01 shape comp-2 value 0.1.
01 period comp-2 value 100.
01 level comp-2.
01 chance comp-2.
01 bad-scale comp-2 value -2.
01 x comp-2 value 12.
01 rc binary-long.
01 ptr usage pointer.
01 shown pic -(5)9.9(6).
01 kind-word pic x(32).
01 field-word pic x(32).
linkage section.
01 name-txt pic x(64).

procedure division.
main.
    *> The level that one block in 100 passes, then the chance to pass it.
    call "rm_extreme_gev_return_level" using by value period loc scale shape
        by reference level rm-extreme-error-detail returning rc
    end-call
    if rc not = RM-EXTREME-OK
        display "return level failed"
        stop run returning 1
    end-if
    call "rm_extreme_gev_sf" using by value level loc scale shape
        by reference chance rm-extreme-error-detail returning rc
    end-call
    if rc not = RM-EXTREME-OK
        display "exceedance probability failed"
        stop run returning 1
    end-if
    move level to shown
    display "return level:" shown
    move chance to shown
    display "exceedance probability:" shown

    *> A scale below 0 is an error. The program goes on.
    call "rm_extreme_gev_cdf" using by value x loc bad-scale shape
        by reference chance rm-extreme-error-detail returning rc
    end-call
    call "rm_extreme_error_kind_name" using by value rc returning ptr end-call
    set address of name-txt to ptr
    *> The name ends with a NUL byte: keep the text before it.
    unstring name-txt delimited by low-value into kind-word end-unstring
    display "error: " function trim(kind-word trailing)
    unstring rm-detail-field delimited by low-value into field-word end-unstring
    display "field: " function trim(field-word trailing)
    stop run returning 0.

end program quickstart.
