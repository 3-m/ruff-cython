# parse_options: {"mode": "cython"}
cdef extern from *:
    cppclass Outer:
        @decorator
        cppclass Inner:
            pass
        @decorator
        ctypedef int size_type
        @decorator
        enum Kind:
            FIRST
