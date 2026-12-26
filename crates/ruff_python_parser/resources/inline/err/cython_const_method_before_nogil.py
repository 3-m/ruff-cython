# parse_options: {"mode": "cython"}
cdef extern from *:
    cdef cppclass Box:
        int before_nogil() const nogil
        int before_except() const except -1
        int after_nogil() nogil const
