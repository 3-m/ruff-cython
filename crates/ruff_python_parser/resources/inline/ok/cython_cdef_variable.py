# parse_options: {"mode": "cython"}
cdef int x
cdef int x = 1
cdef int a, b = 2, c
cdef unsigned long long big
cdef Py_ssize_t n = 0
cdef double complex z
cdef object o = None
cdef type t
cdef spam
cdef public int visible
cdef readonly double ratio
cdef extern int external
cdef api int exported
cdef inline int fast
cpdef int both = 3
cdef int renamed "c_name" = 4
