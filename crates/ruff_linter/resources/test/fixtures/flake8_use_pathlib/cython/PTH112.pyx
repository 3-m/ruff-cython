import os

# Python baseline - should report
def python_isdir():
    is_dir = os.path.isdir("/foo")  # PTH112

# cdef function
cdef cdef_isdir():
    is_dir = os.path.isdir("/tmp")  # PTH112

# cpdef function
cpdef cpdef_isdir():
    is_dir = os.path.isdir("/tmp/x")  # PTH112

# cdef class
cdef class IsdirClass:
    def py_method(self):
        is_dir = os.path.isdir("/x")  # PTH112

    cdef cdef_method(self):
        is_dir = os.path.isdir("/y")  # PTH112

    cpdef cpdef_method(self):
        is_dir = os.path.isdir("/z")  # PTH112

# Negative case - should not report
def no_report():
    x = "isdir"
