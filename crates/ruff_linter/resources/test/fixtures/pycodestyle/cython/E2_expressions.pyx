# Cython code is still Python code between the declarations, and a spacing mistake in an
# expression is reported there exactly as it is in a `.py` file.

cdef int a = 1
cdef int b = 2

cdef int product = a*b  # E226
cdef int masked = a&b  # E227
cdef int shifted = a<<b  # E227
cdef bint compared = a<b  # E225
widened   = a + b  # E221

# Whitespace before an f-string debug `=` is included in the rendered string.
debug = f"{a  =}"


# A parameter with no C type is an ordinary Python keyword argument default.
def python_default(n = 1):  # E251
    return n


cdef void missing_space(int x,int y) noexcept nogil:  # E231
    pass


cdef int uses_locals():
    cdef int local = a *b  # E226
    return local
