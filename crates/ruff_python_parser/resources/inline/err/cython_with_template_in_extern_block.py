# parse_options: {"mode": "cython"}
cdef extern from "x.h":
    with template[T]:
        void swap(T& a, T& b)
