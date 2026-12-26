# distutils: language = c++
# Cython accepts these decorators and ignores them. The formatter keeps them as written.
def decorator(value):
    return value


@decorator
cdef:
    int counter


cdef extern from *:
    cppclass Outer:
        @decorator  # Trailing comment.
        cppclass Inner:
            pass

        @decorator
        ctypedef int size_type
