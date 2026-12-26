# C and C++ declaration headers consist almost entirely of C syntax.

cdef extern from "<vector>" namespace "std":
    cdef cppclass vector[T]:
        void push_back(T&) except +
        size_t size()


cdef extern from "api.h":
    ctypedef struct Config:
        int width
        char *name

    int compute(const Config *config, double *out) nogil


cdef int shared_counter
cdef Config* default_config
cdef vector[int] numbers
