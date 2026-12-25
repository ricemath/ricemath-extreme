*> Replay of the native call stream (made from the repository fixtures) through the C library.
*> Given a stream row, when the C function is called with CALL, then rcode, field and result bits agree.
identification division.
program-id. replay.
environment division.
input-output section.
file-control.
    select stream assign to dynamic ws-path organization line sequential file status fs.
data division.
file section.
fd stream.
01 line-rec pic x(8192).
working-storage section.
copy rmdetail.
01 ws-path pic x(4096).
01 fs pic xx.
01 v-tab.
   05 v comp-2 occurs 512.
01 v-bytes redefines v-tab.
   05 v-b pic x(8) occurs 512.
01 res-tab.
   05 res comp-2 occurs 16.
01 res-bytes redefines res-tab.
   05 res-b pic x(8) occurs 16.
01 exp-tab.
   05 exp-b pic x(8) occurs 16.
01 nv binary-long.
01 n binary-long.
01 rcode binary-long.
01 want binary-long.
01 findex binary-long.
01 single binary-long.
01 rows binary-long value 0.
01 failures binary-long value 0.
01 total binary-long value -1.
01 seen-tab.
   05 seen binary-long occurs 128 value 0.
01 starts-tab.
   05 col-start binary-long occurs 9.
01 line-len binary-long.
01 ncol binary-long.
01 p binary-long.
01 k binary-long.
01 amount binary-long.
01 b binary-long.
01 hi binary-long.
01 lo binary-long.
01 byte-value binary-long.
01 col-from binary-long.
01 col-to binary-long.
01 col-no binary-long.
01 chr pic x.
01 digit binary-long.
01 good pic x.
01 want-field pic x(32).
01 got-field pic x(32).
01 text-buf pic x(64).
01 text-len binary-long.
01 case-name pic x(64).

procedure division.
main.
    accept ws-path from environment "RICEMATH_EXTREME_RESULTS"
    if ws-path = spaces
        display "RICEMATH_EXTREME_RESULTS must name fixture_results.tsv"
        stop run returning 2
    end-if
    open input stream
    if fs not = "00"
        display "cannot open the stream"
        stop run returning 2
    end-if
    perform until 1 = 0
        read stream at end exit perform end-read
        if line-rec(1:4) = "END "
            move function numval(line-rec(5:20)) to total
            exit perform
        end-if
        perform one-row
    end-perform
    close stream
    display "replay: " rows " rows, " failures " failures"
    if rows = 0 or rows not = total
        display "the stream is incomplete"
        stop run returning 1
    end-if
    perform varying k from 1 until k > 102
        if seen(k) = 0
            display "a function has no row: case " k
            stop run returning 1
        end-if
    end-perform
    if failures > 0
        stop run returning 1
    end-if
    stop run returning 0.

one-row.
    *> Columns: R, type, function, case, arguments, results, rcode, field.
    compute line-len = function length(function trim(line-rec trailing))
    move 1 to ncol
    move 1 to col-start(1)
    perform varying p from 1 until p > line-len
        if line-rec(p:1) = x"09" and ncol < 8
            add 1 to ncol
            compute col-start(ncol) = p + 1
        end-if
    end-perform
    if ncol not = 8
        display "a stream row needs 8 columns"
        stop run returning 2
    end-if
    compute col-start(9) = line-len + 2
    move 2 to col-no
    perform column-text
    move 0 to single
    if text-buf(1:3) = "f32"
        move 1 to single
    end-if
    move 3 to col-no
    perform column-text
    move function numval(text-buf) to findex
    move 4 to col-no
    perform column-text
    move text-buf to case-name
    move 5 to col-no
    perform hex-column
    move amount to nv
    perform varying k from 1 until k > amount
        move exp-b(k) to v-b(k)
    end-perform
    move 6 to col-no
    perform hex-column
    move 7 to col-no
    perform column-text
    move function numval(text-buf) to want
    move 8 to col-no
    perform column-text
    move text-buf to want-field
    if want-field = "-"
        move spaces to want-field
    end-if
    call "rm-dispatch" using findex single v-tab nv res-tab n rcode
        rm-extreme-error-detail
    end-call
    move "Y" to good
    if rcode not = want
        move "N" to good
    end-if
    if good = "Y" and rcode = 0
        if n not = amount
            move "N" to good
        end-if
        perform varying k from 1 until k > n
            if res-b(k) not = exp-b(k)
                move "N" to good
            end-if
        end-perform
    end-if
    if good = "Y" and rcode not = 0
        move rm-detail-field to got-field
        inspect got-field replacing all low-value by space
        if got-field not = want-field
            move "N" to good
        end-if
    end-if
    add 1 to rows
    compute k = findex * 2 + single + 1
    add 1 to seen(k)
    if good = "N"
        add 1 to failures
        if failures <= 10
            display "FAIL function " findex " case " function trim(case-name)
                ": rcode " rcode ", expected " want " field " rm-detail-field
                " reason " rm-detail-reason(1:60) " n " nv " idx " rm-detail-index " fnd " rm-detail-found-value " exp " rm-detail-expected-value
        end-if
    end-if.

*> text-buf is column col-no (up to 64 characters, blank filled).
column-text.
    move col-start(col-no) to col-from
    compute col-to = col-start(col-no + 1) - 2
    move spaces to text-buf
    compute text-len = col-to - col-from + 1
    if text-len > 64
        move 64 to text-len
    end-if
    if text-len > 0
        move line-rec(col-from:text-len) to text-buf
    end-if.

*> exp-b holds the 8 bytes of each 16-digit hexadecimal f64 pattern of column col-no.
hex-column.
    move col-start(col-no) to col-from
    compute col-to = col-start(col-no + 1) - 2
    move 0 to amount
    if col-to - col-from + 1 >= 16
        compute amount = (col-to - col-from + 2) / 17
    end-if
    perform varying k from 1 until k > amount
        perform varying b from 0 until b > 7
            compute p = col-from + 17 * (k - 1) + 2 * b
            move line-rec(p:1) to chr
            perform hex-digit
            move digit to hi
            move line-rec(p + 1:1) to chr
            perform hex-digit
            move digit to lo
            compute byte-value = hi * 16 + lo
            *> little endian: the first pair is the last byte
            move function char(byte-value + 1) to exp-b(k)(8 - b:1)
        end-perform
    end-perform.

hex-digit.
    compute digit = function ord(chr) - 1
    evaluate true
        when digit >= 97 subtract 87 from digit
        when digit >= 65 subtract 55 from digit
        when other subtract 48 from digit
    end-evaluate.

end program replay.
