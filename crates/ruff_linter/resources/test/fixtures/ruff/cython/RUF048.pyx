import sys

tuple(map(int, sys.__version__.split(".")))  # RUF048

# cdef function
cdef tuple cdef_version():
    x = 1
    return tuple(map(int, sys.__version__.split(".")))  # RUF048

# cpdef function
cpdef tuple cpdef_version():
    return tuple(map(int, sys.__version__.split(".")))  # RUF048

# cdef class
cdef class VersionClass:
    def get(self):
        return tuple(map(int, sys.__version__.split(".")))  # RUF048
