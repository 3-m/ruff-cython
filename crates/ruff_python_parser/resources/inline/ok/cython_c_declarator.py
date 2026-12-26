# parse_options: {"mode": "cython"}
cdef int *a
cdef int* b
cdef int * c
cdef int **d
cdef int * const e
cdef int f[10]
cdef int g[3][4]
cdef int h[]
cdef Foo &i
cdef int (*callback)(int, double)
cdef int *returns_pointer(int)
