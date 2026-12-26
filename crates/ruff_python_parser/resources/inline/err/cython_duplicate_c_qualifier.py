# parse_options: {"mode": "cython"}
cdef const const int a = 1
cdef volatile volatile int b = 1
cdef int * const const c = NULL
cdef int * restrict restrict d = NULL
