import os

# Python baseline - should report
def python_rmdir():
    os.rmdir("/foo")  # PTH106

# cdef function
cdef cdef_rmdir():
    os.rmdir("/tmp")  # PTH106

# cpdef function
cpdef cpdef_rmdir():
    os.rmdir("/tmp/x")  # PTH106

# cdef class
cdef class RmdirClass:
    def py_method(self):
        os.rmdir("/x")  # PTH106

    cdef cdef_method(self):
        os.rmdir("/y")  # PTH106

    cpdef cpdef_method(self):
        os.rmdir("/z")  # PTH106

# Negative case - should not report
def no_report():
    path = "/foo"
    x = "rmdir"
