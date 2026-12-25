*> Given the -U copybook entries and the C _propagate calls, when they run, then the values
*> agree with the plain calls, bad deviations name std_dev, near limits give a note and a jump
*> gives no output. Lines on stdin ("name n v1 .. vn") are run with deviation 0.000001 and printed.
identification division.
program-id. uncertain.
environment division.
input-output section.
file-control.
    select stdin-file assign to keyboard organization line sequential.
data division.
file section.
fd stdin-file.
01 stdin-rec pic x(400).
working-storage section.
copy rmconst.
copy rmdetail.
copy rmuncert.
01 rc binary-long.
01 ptr usage pointer.
01 note-txt pic x(128) based.
01 fails binary-long value 0.
01 plain-out comp-2.
01 inf-bits binary-double unsigned value 9218868437227405312.
01 inf redefines inf-bits comp-2.
01 nan-bits binary-double unsigned value 9221120237041090560.
01 nan redefines nan-bits comp-2.
01 which pic x(12).
01 text-line pic x(128).
01 line-txt pic x(400).
01 fld-tab.
   05 fld pic x(40) occurs 12.
01 entry-name pic x(32).
01 line-n binary-long.
01 i binary-long.
01 w-vals.
   05 w-val comp-2 occurs 5.
01 w-sds.
   05 w-sd comp-2 occurs 5.
*> Three result slots of 24 bytes each, the size of the C struct (value, deviation, note, pad).
01 w-outs.
   05 w-out.
      10 w-out-value comp-2.
      10 w-out-std comp-2.
      10 w-out-note binary-long.
      10 filler binary-long.
   05 w-out2.
      10 w-out2-value comp-2.
      10 w-out2-std comp-2.
      10 w-out2-note binary-long.
      10 filler binary-long.
   05 w-out3.
      10 w-out3-value comp-2.
      10 w-out3-std comp-2.
      10 w-out3-note binary-long.
      10 filler binary-long.
01 w-nout binary-long.
01 w-grad.
   05 w-g comp-2 occurs 15.
01 w-corr.
   05 w-c comp-2 occurs 9.
01 w-var comp-2.
01 j binary-long.
01 k binary-long.
01 shown pic x(30).
01 count-shown pic 9.
01 eof-flag pic 9 value 0.

procedure division.
main.
    perform scenarios
    open input stdin-file
    perform until eof-flag = 1
        read stdin-file into line-txt
            at end move 1 to eof-flag
        end-read
        if eof-flag = 0 and line-txt not = spaces
            perform replay-line
        end-if
    end-perform
    close stdin-file
    if fails > 0
        display "FAILS " fails
        stop run returning 1
    end-if
    display "uncertain: all checks passed"
    stop run returning 0.


scenarios.
    *> Plain argument order with a measured scale: the deviation of 0.6 reaches the bound.
    move 1.0 to rm-gev-cdf-u-value(1)
    move 0.0 to rm-gev-cdf-u-value(2)
    move 1.0 to rm-gev-cdf-u-value(3)
    move 0.1 to rm-gev-cdf-u-value(4)
    move 0 to rm-gev-cdf-u-std-dev(1) rm-gev-cdf-u-std-dev(2) rm-gev-cdf-u-std-dev(4)
    move 0.6 to rm-gev-cdf-u-std-dev(3)
    call rm-gev-cdf-u-entry using by reference rm-gev-cdf-u-values rm-gev-cdf-u-std-devs
        omitted rm-gev-cdf-u-out rm-gev-cdf-u-gradient rm-extreme-error-detail
        returning rc
    end-call
    if rc not = 0 add 1 to fails display "near-limit call failed" end-if
    *> The note is kind + 256 * (input position + 1): the kind is the rest after 256.
    if function mod(rm-gev-cdf-u-out-note, 256) not = RM-EXTREME-NOTE-NEAR-LIMIT
        or function integer-part(rm-gev-cdf-u-out-note / 256) not = 3
        add 1 to fails display "near-limit note: " rm-gev-cdf-u-out-note
    end-if
    if rm-gev-cdf-u-out-std-dev not > 0 add 1 to fails display "near-limit result" end-if
    *> The propagate call gives the kind. Name the input: run it again with one deviation at a time.
    move spaces to which
    perform varying i from 1 until i > 4
        move rm-gev-cdf-u-std-dev(i) to w-sd(i)
        move 0 to rm-gev-cdf-u-std-dev(i)
    end-perform
    perform varying i from 1 until i > 4
        move w-sd(i) to rm-gev-cdf-u-std-dev(i)
        call rm-gev-cdf-u-entry using by reference rm-gev-cdf-u-values rm-gev-cdf-u-std-devs
            omitted rm-gev-cdf-u-out rm-gev-cdf-u-gradient rm-extreme-error-detail
            returning rc
        end-call
        if rm-gev-cdf-u-out-note not = 0 move rm-gev-cdf-u-name(i) to which end-if
        move 0 to rm-gev-cdf-u-std-dev(i)
    end-perform
    if which not = "scale" add 1 to fails display "near-limit input: " which end-if
    move w-sd(3) to rm-gev-cdf-u-std-dev(3)
    call "rm_extreme_note_text" using by value rm-gev-cdf-u-out-note returning ptr end-call
    set address of note-txt to ptr
    unstring note-txt delimited by low-value into text-line
    display "note: " function trim(text-line trailing)

    *> A negative deviation is an error that names std_dev, and no output is written.
    move -1 to rm-gev-cdf-u-std-dev(1)
    move 7 to rm-gev-cdf-u-out-value
    call rm-gev-cdf-u-entry using by reference rm-gev-cdf-u-values rm-gev-cdf-u-std-devs
        omitted rm-gev-cdf-u-out rm-gev-cdf-u-gradient rm-extreme-error-detail
        returning rc
    end-call
    if function mod(rc, 256) not = RM-EXTREME-INVALID-STD-DEV
        add 1 to fails display "negative deviation status " rc
    end-if
    inspect rm-detail-field replacing all low-value by space
    if rm-detail-field not = "std_dev"
        add 1 to fails display "field: " function trim(rm-detail-field trailing)
    end-if
    if rm-gev-cdf-u-out-value not = 7 add 1 to fails display "output written" end-if
    display "std_dev error: " function trim(rm-detail-field trailing)

    *> The same call with an infinite deviation.
    move 1.0 to rm-gev-cdf-u-std-dev(1)
    move inf to rm-gev-cdf-u-std-dev(1)
    call rm-gev-cdf-u-entry using by reference rm-gev-cdf-u-values rm-gev-cdf-u-std-devs
        omitted rm-gev-cdf-u-out rm-gev-cdf-u-gradient rm-extreme-error-detail
        returning rc
    end-call
    if function mod(rc, 256) not = RM-EXTREME-INVALID-STD-DEV
        add 1 to fails display "infinite deviation status " rc
    end-if

    *> A core error keeps its reason: a negative scale.
    move 0 to rm-gev-cdf-u-std-dev(1)
    move 0 to rm-gev-cdf-u-std-dev(3)
    move -2.0 to rm-gev-cdf-u-value(3)
    call rm-gev-cdf-u-entry using by reference rm-gev-cdf-u-values rm-gev-cdf-u-std-devs
        omitted rm-gev-cdf-u-out rm-gev-cdf-u-gradient rm-extreme-error-detail
        returning rc
    end-call
    if rc = 0 add 1 to fails display "core error status" end-if
    inspect rm-detail-field replacing all low-value by space
    if rm-detail-field not = "scale"
        add 1 to fails display "core error field: " rm-detail-field
    end-if
    display "core error: " function trim(rm-detail-reason trailing)

    *> A jump: the GPD density at its threshold has one output, so the call fails.
    move 1.0 to rm-gpd-pdf-u-value(1)
    move 1.0 to rm-gpd-pdf-u-value(2)
    move 1.0 to rm-gpd-pdf-u-value(3)
    move 0.1 to rm-gpd-pdf-u-value(4)
    move 0.1 to rm-gpd-pdf-u-std-dev(1)
    move 0 to rm-gpd-pdf-u-std-dev(2) rm-gpd-pdf-u-std-dev(3) rm-gpd-pdf-u-std-dev(4)
    call rm-gpd-pdf-u-entry using by reference rm-gpd-pdf-u-values rm-gpd-pdf-u-std-devs
        omitted rm-gpd-pdf-u-out rm-gpd-pdf-u-gradient rm-extreme-error-detail
        returning rc
    end-call
    if rc = 0 add 1 to fails display "jump should fail" end-if
    display "jump: " function trim(rm-detail-reason trailing)

    *> A correlated case: the l1 deviation of gev_l_moments uses the full gradient and the
    *> correlation matrix, std^2 = sum over i, j of g(i) g(j) sd(i) sd(j) c(i,j).
    move 1.0 to rm-gev-l-moments-u-value(1)
    move 2.0 to rm-gev-l-moments-u-value(2)
    move 0.1 to rm-gev-l-moments-u-value(3)
    move 0.1 to rm-gev-l-moments-u-std-dev(1)
    move 0.2 to rm-gev-l-moments-u-std-dev(2)
    move 0.01 to rm-gev-l-moments-u-std-dev(3)
    perform varying i from 1 until i > 9
        move 0 to rm-gev-l-moments-u-cell(i)
    end-perform
    move 1 to rm-gev-l-moments-u-cell(1) rm-gev-l-moments-u-cell(5) rm-gev-l-moments-u-cell(9)
    move 0.5 to rm-gev-l-moments-u-cell(2) rm-gev-l-moments-u-cell(4)
    call "rm_extreme_gev_l_moments_propagate" using by reference rm-gev-l-moments-u-values
        rm-gev-l-moments-u-std-devs rm-gev-l-moments-u-correlation
        rm-gev-l-moments-u-out-1 rm-gev-l-moments-u-out-2 rm-gev-l-moments-u-out-3
        rm-gev-l-moments-u-gradient rm-extreme-error-detail returning rc
    end-call
    if rc not = 0 add 1 to fails display "correlated call failed " rc end-if
    move 0 to w-var
    perform varying i from 1 until i > 3
        perform varying j from 1 until j > 3
            compute w-var = w-var + rm-gev-l-moments-u-grad(i) * rm-gev-l-moments-u-grad(j)
                * rm-gev-l-moments-u-std-dev(i) * rm-gev-l-moments-u-std-dev(j)
                * rm-gev-l-moments-u-cell((i - 1) * 3 + j)
        end-perform
    end-perform
    compute w-var = function abs(function sqrt(w-var) - rm-gev-l-moments-u-out-1-std-dev)
    if w-var > 0.000000001 add 1 to fails display "correlated std_dev " w-var end-if
    display "correlated: l1 std_dev " rm-gev-l-moments-u-out-1-std-dev

    *> A seam: gev_l_kurtosis at shape 0 (the Gumbel limit) gives its result, no error.
    move 0 to rm-gev-l-kurtosis-u-value(1)
    move 0.01 to rm-gev-l-kurtosis-u-std-dev(1)
    call "rm_extreme_gev_l_kurtosis_propagate" using by reference rm-gev-l-kurtosis-u-values
        rm-gev-l-kurtosis-u-std-devs omitted rm-gev-l-kurtosis-u-out
        rm-gev-l-kurtosis-u-gradient rm-extreme-error-detail returning rc
    end-call
    if rc not = 0 add 1 to fails display "seam call failed " rc end-if
    display "seam: l-kurtosis note " rm-gev-l-kurtosis-u-out-note

    *> A near limit with a new form: gev_return_period with the scale deviation at its bound.
    move 5.0 to rm-gev-return-period-u-value(1)
    move 0.0 to rm-gev-return-period-u-value(2)
    move 1.0 to rm-gev-return-period-u-value(3)
    move 0.1 to rm-gev-return-period-u-value(4)
    move 0 to rm-gev-return-period-u-std-dev(1) rm-gev-return-period-u-std-dev(2)
        rm-gev-return-period-u-std-dev(4)
    move 0.6 to rm-gev-return-period-u-std-dev(3)
    call "rm_extreme_gev_return_period_propagate" using by reference rm-gev-return-period-u-values
        rm-gev-return-period-u-std-devs omitted rm-gev-return-period-u-out
        rm-gev-return-period-u-gradient rm-extreme-error-detail returning rc
    end-call
    if rc not = 0 add 1 to fails display "return period call failed " rc end-if
    if function mod(rm-gev-return-period-u-out-note, 256) not = RM-EXTREME-NOTE-NEAR-LIMIT
        add 1 to fails display "return period note " rm-gev-return-period-u-out-note
    end-if

    *> A corner: the GPD cdf at its threshold gives the result with near_limit.
    move 1.0 to rm-gpd-cdf-u-value(1) rm-gpd-cdf-u-value(2) rm-gpd-cdf-u-value(3)
    move 0.1 to rm-gpd-cdf-u-value(4)
    move 0.1 to rm-gpd-cdf-u-std-dev(1)
    move 0 to rm-gpd-cdf-u-std-dev(2) rm-gpd-cdf-u-std-dev(3) rm-gpd-cdf-u-std-dev(4)
    call rm-gpd-cdf-u-entry using by reference rm-gpd-cdf-u-values rm-gpd-cdf-u-std-devs
        omitted rm-gpd-cdf-u-out rm-gpd-cdf-u-gradient rm-extreme-error-detail
        returning rc
    end-call
    if rc not = 0 or function mod(rm-gpd-cdf-u-out-note, 256) not = RM-EXTREME-NOTE-NEAR-LIMIT
        add 1 to fails display "corner: " rc " " rm-gpd-cdf-u-out-note
    end-if.

replay-line.
    unstring line-txt delimited by all space into fld(1) fld(2) fld(3) fld(4) fld(5) fld(6)
        fld(7) fld(8) fld(9) fld(10) fld(11) fld(12)
    end-unstring
    move function numval(fld(2)) to line-n
    move fld(1) to entry-name
    perform varying i from 1 until i > line-n
        move function numval-f(fld(2 + i)) to w-val(i)
        move 0.000001 to w-sd(i)
    end-perform
    call "rm-udispatch" using entry-name w-vals w-sds w-outs w-grad
        rm-extreme-error-detail rc w-nout
    end-call
    *> One ROW line for each output: name (name#k for the outputs of a three-output call).
    perform varying k from 1 until k > w-nout
        evaluate k
            when 1 display "ROW " function trim(fld(1)) with no advancing
            when 2 display "ROW " function trim(fld(1)) "#2" with no advancing
            when 3 display "ROW " function trim(fld(1)) "#3" with no advancing
        end-evaluate
        if k = 1 display " " rc " " w-out-note " " w-out-value " " w-out-std with no advancing end-if
        if k = 2 display " " rc " " w-out2-note " " w-out2-value " " w-out2-std with no advancing end-if
        if k = 3 display " " rc " " w-out3-note " " w-out3-value " " w-out3-std with no advancing end-if
        perform varying i from 1 until i > line-n
            display " " w-g((k - 1) * line-n + i) with no advancing
        end-perform
        display " "
    end-perform.

end program uncertain.
