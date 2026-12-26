# Every spelling in this file is valid, idiomatic Cython, so none of it may be reported.

# Cython accepts the pointer star next to either the type or the name, and both
# spellings are common in real code. Neither is multiplication.
cdef int* a
cdef int *b
cdef int **c
cdef int ** d

cdef int value = 1
cdef int* p = &value

cdef struct Datetime:
    int ps, as

cdef Datetime datetime
datetime.ps = datetime.as = 0

# Declarations are routinely aligned into columns, in Cython as in C.
cdef char              *aligned_name
cdef int   aligned_width  = 1
cdef double aligned_scale = 2.0

# `<int>value` is a cast, not a pair of comparisons.
w = <int>value
x = <int?>value
y = <object>value
z = <int>(value + 1)

# Memoryview slices spell their axes with `:` and `::1` inside the brackets.
cdef int[:, ::1] matrix
cdef double[::1] contiguous


cdef void takes_view(int[:, ::1] buf) noexcept nogil:
    pass


# The `?`, `*` and `+` of an exception specification are not operators.
cdef int may_raise() except? -1:
    return value


cdef int may_raise_negative() except -1:
    return value


cdef void may_raise_star() except *:
    pass


# A C-typed parameter writes its default the C way, and the spaced-out spelling is
# equally valid.
def python_level(int n=1, double scale = 2.0):
    return n


cdef object c_level(int n=1, char *name=NULL):
    return n


# The brackets of a memoryview return type are not type parameters, so `:` needs no
# space after it.
cdef double[:] column(double[:, ::1] buf):
    return buf[::2, 0]


cpdef int[::1] contiguous(int[::1] buf):
    return buf


ctypedef fused number_view:
    int[:, ::1]
    float[:, ::1]


# `&` is the address-of operator after `=`, `(`, `,` and `return`.
cdef int *address_of(int *out, int n):
    out = &n
    return &n
