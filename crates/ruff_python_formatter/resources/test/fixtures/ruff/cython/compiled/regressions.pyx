# Every file in this directory must still compile with the pinned Cython after formatting, and
# Cython must parse the formatted file to the same tree.

# A trailing comment on a synthesized `pass` must not add blank lines on every format. Empty enums
# are only allowed in an `extern` block.
cdef extern from *:
    cdef enum CommentedNothing:  # Header comment.
        pass  # Trailing comment.

    int after_commented_nothing


ctypedef fused number_t:
    int  # Trailing comment.
    double


cdef number_t twice(number_t value):
    return value * 2


# Cython accepts a repeated `inline`, and it stays in the parse tree.
cdef inline inline int repeated_inline():
    return 1


cdef inline inline int repeated_inline_declaration
