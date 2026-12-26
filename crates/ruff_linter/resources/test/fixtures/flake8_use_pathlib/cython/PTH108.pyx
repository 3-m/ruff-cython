import os

# Python baseline - should report
def python_unlink():
    os.unlink("/foo")  # PTH108

# cdef function
cdef cdef_unlink():
    os.unlink("/tmp")  # PTH108

# cpdef function
cpdef cpdef_unlink():
    os.unlink("/tmp/x")  # PTH108

# cdef class
cdef class UnlinkClass:
    def py_method(self):
        os.unlink("/x")  # PTH108

    cdef cdef_method(self):
        os.unlink("/y")  # PTH108

    cpdef cpdef_method(self):
        os.unlink("/z")  # PTH108

# Negative case - should not report
def no_report():
    path = "/foo"
    x = "unlink"
