# The name between the two comparisons of a counted loop must be a bare identifier, even when the
# loop target before `from` is written in parentheses.
def parenthesized_target(int n):
    cdef int i
    cdef int total = 0
    for (i) from 0 <= i < n:
        total += i
    return total


def plain_target(int n):
    cdef int i
    cdef int total = 0
    for i from 0 <= i < n by 2:  # Trailing comment.
        total += i
    return total


def short_form(int n):
    cdef int i
    cdef int total = 0
    for 0 <= i < n:
        total += i
    return total
