import os

# Python baseline - should report
def python_mkdir():
    os.mkdir("/foo")  # PTH102

# cdef function
cdef cdef_mkdir():
    os.mkdir("/tmp")  # PTH102

# cpdef function
cpdef cpdef_mkdir():
    os.mkdir("/tmp/x")  # PTH102

# cdef class
cdef class MkdirClass:
    def py_method(self):
        os.mkdir("/x")  # PTH102

    cdef cdef_method(self):
        os.mkdir("/y")  # PTH102

    cpdef cpdef_method(self):
        os.mkdir("/z")  # PTH102

# Negative case - should not report
def no_report():
    path = "/foo"
    x = "mkdir"
