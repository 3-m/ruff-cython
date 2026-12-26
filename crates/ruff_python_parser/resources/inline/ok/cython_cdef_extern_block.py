# parse_options: {"mode": "cython"}
cdef extern from "stdlib.h":
    void *malloc(size_t size)
    void free(void *ptr)
cdef extern from "stdio.h" nogil:
    int printf(const char *fmt, ...)
cdef extern from *:
    """
    #define MY_MACRO 1
    """
    int MY_MACRO
cdef extern from "<vector>" namespace "std" nogil:
    pass
cdef extern from * namespace "outer":
    pass
cdef extern from "empty.h": pass
cdef import from "legacy.h":
    int old_style
cdef extern from "<omp.h>":
    extern void omp_set_num_threads(int) nogil
    public api int omp_get_num_threads()
