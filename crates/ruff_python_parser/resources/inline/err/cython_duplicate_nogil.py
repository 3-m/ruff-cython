# parse_options: {"mode": "cython"}
cdef extern from *:
    void twice() nogil nogil
    void around() nogil noexcept nogil
