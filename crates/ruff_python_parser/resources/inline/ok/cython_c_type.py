# parse_options: {"mode": "cython"}
cdef const char *text
cdef volatile int flag
cdef const int[:] frozen_view
cdef int[:, ::1] contiguous
cdef double[::1] row
cdef vector[int] numbers
cdef vector[int][4] grid
cdef map[string, vector[int]] index
cdef np.ndarray[double, ndim=2] matrix
cdef object[long double, ndim=3, mode='fortran'] buffer
cdef vector[int].iterator it
cdef (int, double) pair
cdef (int*) grouped
