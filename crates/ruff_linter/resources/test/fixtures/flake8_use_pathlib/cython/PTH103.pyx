import os

# Python baseline - should report
def python_makedirs():
    os.makedirs("/foo/bar")  # PTH103

# cdef function
cdef cdef_makedirs():
    os.makedirs("/tmp/x")  # PTH103

# cpdef function
cpdef cpdef_makedirs():
    os.makedirs("/tmp/y/z")  # PTH103

# cdef class
cdef class MakedirsClass:
    def py_method(self):
        os.makedirs("/x")  # PTH103

    cdef cdef_method(self):
        os.makedirs("/y")  # PTH103

    cpdef cpdef_method(self):
        os.makedirs("/z")  # PTH103

# Negative case - should not report
def no_report():
    path = "/foo"
    x = "makedirs"
