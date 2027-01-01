*> Given a linked library, when version is called twice, then it returns stable NUL-terminated text.
identification division.
program-id. version-check.
data division.
working-storage section.
copy rmextra.
01 again usage pointer.
01 version-word pic x(64).
01 i binary-long.
linkage section.
01 version-text pic x(64).
procedure division.
main.
    CALL "rm_extreme_version" RETURNING RM-EXTRA-VERSION END-CALL
    if RM-EXTRA-VERSION = null
        display "FAIL version pointer"
        stop run returning 1
    end-if
    set address of version-text to RM-EXTRA-VERSION
    move spaces to version-word
    unstring version-text delimited by low-value into version-word end-unstring
    if version-word = spaces or version-word(1:1) < "0" or version-word(1:1) > "9"
        display "FAIL version text"
        stop run returning 1
    end-if
    move 1 to i
    perform until i > 64 or version-text(i:1) = low-value
        add 1 to i
    end-perform
    if i > 64
        display "FAIL version terminator"
        stop run returning 1
    end-if
    call "rm_extreme_version" returning again end-call
    if again not = RM-EXTRA-VERSION
        display "FAIL version lifetime"
        stop run returning 1
    end-if
    display "version: " function trim(version-word)
    stop run returning 0.
end program version-check.
