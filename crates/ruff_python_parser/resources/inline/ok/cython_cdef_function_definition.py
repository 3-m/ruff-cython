# parse_options: {"mode": "cython"}
cdef int square(int x):
    return x * x
cdef inline int clamp(int v, int lo, int hi) except? -1 nogil:
    return v
cdef inline inline int repeated(int v):
    return v
cpdef double area(double r):
    return 3.14 * r * r
cdef void log(const char *message) nogil:
    pass
cdef api int exported(int x):
    return x
cdef public void visible():
    pass
cdef untyped(x, y):
    return x
cdef int renamed "c_name"(int x):
    return x
@decorator
cpdef int decorated(int x):
    return x
